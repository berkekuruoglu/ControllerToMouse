#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod config;
mod cursor;
mod i18n;
mod input;
mod osd;
mod output;
mod state;
mod tray;
mod ui;
mod worker;

use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use eframe::egui;
use tray_icon::TrayIconEvent;
use tray_icon::menu::MenuEvent;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::HRAWINPUT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetMessageW,
    HWND_MESSAGE, MSG, PM_REMOVE, PeekMessageW, PostMessageW, PostQuitMessage, RegisterClassW,
    TranslateMessage, WM_APP, WM_DESTROY, WM_INPUT, WM_INPUT_DEVICE_CHANGE, WNDCLASSW,
};

use i18n::Language;
use input::InputHub;
use input::raw_hid::{RawHidReceiver, RawHidStore};
use state::StatusSnapshot;
use tray::TrayController;
use ui::{DemoOptions, LiveAppWiring, PanelApp, home, theme};
use worker::{WorkerCommand, WorkerContext};

const MSG_WINDOW_CLASS: &str = "ControllerToMouse_MsgWindow";
const WM_APP_SHOW_UI: u32 = WM_APP + 2;

struct RawHidThreadState {
    receiver: RawHidReceiver,
    show_request: Arc<AtomicBool>,
    wake_ui: Arc<dyn Fn() + Send + Sync>,
}

thread_local! {
    static RAW_HID_STATE: RefCell<Option<RawHidThreadState>> = const { RefCell::new(None) };
}

fn main() {
    enable_per_monitor_dpi();

    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        unsafe {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
        println!("ControllerToMouse {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--write-default-config") {
        unsafe {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
        let Some(target) = args.get(pos + 1) else {
            eprintln!("error: --write-default-config requires an output path");
            std::process::exit(1);
        };
        if let Err(err) = config::save_with_header(&PathBuf::from(target), &config::Config::default())
        {
            eprintln!("error: failed to write default config: {err}");
            std::process::exit(1);
        }
        return;
    }

    if args.iter().any(|a| a == "--probe") {
        run_probe_mode();
        return;
    }

    if let Some(demo_cfg) = parse_demo_args(&args) {
        run_demo_mode(demo_cfg);
        return;
    }

    let start_minimized = args.iter().any(|a| a == "--minimized");

    let _single_instance = match SingleInstanceGuard::acquire("Local\\ControllerToMouse_SingleInstance_v1") {
        Some(guard) => guard,
        None => {
            if !start_minimized {
                notify_existing_instance_to_show();
            }
            return;
        }
    };

    let config_path = config::resolve_config_path();
    let (initial_config, config_warning) = config::load_or_create(&config_path);

    let icon_rgba = tray::render_icon_rgba([91, 214, 162], [7, 38, 26]);
    let viewport = egui::ViewportBuilder::default()
        .with_title("ControllerToMouse")
        .with_inner_size(theme::WINDOW_DEFAULT)
        .with_min_inner_size(theme::WINDOW_MIN)
        .with_decorations(false)
        .with_visible(!start_minimized)
        .with_icon(egui::IconData {
            rgba: icon_rgba,
            width: 32,
            height: 32,
        });

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let _ = eframe::run_native(
        "ControllerToMouse",
        native_options,
        Box::new(move |cc| {
            let egui_ctx = cc.egui_ctx.clone();
            let wake_ui: Arc<dyn Fn() + Send + Sync> = {
                let ctx = egui_ctx.clone();
                Arc::new(move || ctx.request_repaint())
            };

            let init_s = i18n::strings(initial_config.language);
            let combo_label = home::format_combo(&initial_config.toggle.combo, &init_s.home.combo_off);
            let tray = TrayController::new(
                initial_config.language,
                combo_label,
                autostart::is_enabled(),
            )
            .map_err(std::io::Error::other)?;

            let (menu_tx, menu_rx) = mpsc::channel::<MenuEvent>();
            let menu_tx = Mutex::new(menu_tx);
            let wake_menu = wake_ui.clone();
            MenuEvent::set_event_handler(Some(Arc::new(move |event| {
                if let Ok(tx) = menu_tx.lock() {
                    let _ = tx.send(event);
                }
                wake_menu();
            })));

            let (tray_tx, tray_rx) = mpsc::channel::<TrayIconEvent>();
            let tray_tx = Mutex::new(tray_tx);
            let wake_tray = wake_ui.clone();
            TrayIconEvent::set_event_handler(Some(move |event| {
                if let Ok(tx) = tray_tx.lock() {
                    let _ = tx.send(event);
                }
                wake_tray();
            }));

            let raw_hid_store = RawHidStore::new();
            let show_request = Arc::new(AtomicBool::new(false));
            let ui_visible = Arc::new(AtomicBool::new(!start_minimized));

            spawn_raw_hid_thread(raw_hid_store.clone(), show_request.clone(), wake_ui.clone());

            let shared_status = Arc::new(Mutex::new(StatusSnapshot::default()));
            let shared_config = Arc::new(Mutex::new(initial_config.clone()));
            let save_result = Arc::new(Mutex::new(None::<Result<(), String>>));
            let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCommand>();

            let worker_ctx = WorkerContext {
                config_path: config_path.clone(),
                initial_config: initial_config.clone(),
                raw_hid_store,
                shared_status: shared_status.clone(),
                shared_config,
                save_result: save_result.clone(),
                ui_visible: ui_visible.clone(),
                osd: Some(osd::OsdToast::spawn()),
                commands: cmd_rx,
                wake_ui,
            };
            thread::spawn(move || worker::run_worker(worker_ctx));

            Ok(Box::new(PanelApp::new_live(
                cc,
                LiveAppWiring {
                    tray,
                    menu_rx,
                    tray_rx,
                    show_request,
                    ui_visible,
                    shared_status,
                    save_result,
                    cmd_tx,
                    config_path,
                    initial_config,
                    config_warning,
                    start_minimized,
                },
            )))
        }),
    );
}

struct ParsedDemo {
    options: DemoOptions,
    size: [f32; 2],
}

fn parse_demo_args(args: &[String]) -> Option<ParsedDemo> {
    let idx = args.iter().position(|a| a == "--demo")?;
    let scenario = args
        .get(idx + 1)
        .cloned()
        .unwrap_or_else(|| "active".to_string());

    let screenshot_path = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let scale = args
        .iter()
        .position(|a| a == "--scale")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<f32>().ok());

    let size = args
        .iter()
        .position(|a| a == "--size")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])
        })
        .unwrap_or(theme::WINDOW_DEFAULT);

    let language = args
        .iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1))
        .and_then(|code| Language::from_code(code))
        .unwrap_or(Language::En);

    Some(ParsedDemo {
        options: DemoOptions {
            scenario,
            language,
            screenshot_path,
            scale,
        },
        size,
    })
}

fn run_demo_mode(parsed: ParsedDemo) {
    let icon_rgba = tray::render_icon_rgba([91, 214, 162], [7, 38, 26]);
    let viewport = egui::ViewportBuilder::default()
        .with_title("ControllerToMouse")
        .with_inner_size(parsed.size)
        .with_min_inner_size(theme::WINDOW_MIN)
        .with_decorations(false)
        .with_icon(egui::IconData {
            rgba: icon_rgba,
            width: 32,
            height: 32,
        });

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let options = parsed.options;
    let _ = eframe::run_native(
        "ControllerToMouse",
        native_options,
        Box::new(move |cc| Ok(Box::new(PanelApp::new_demo(cc, options)))),
    );
}

fn enable_per_monitor_dpi() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn run_probe_mode() {
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
    let config_path = config::resolve_config_path();
    let (cfg, warn) = config::load_or_create(&config_path);
    println!("ControllerToMouse --probe");
    println!("Config path     : {}", config_path.display());
    println!("Language        : {}", cfg.language.native_name());
    if let Some(w) = warn {
        println!("Config warning  : {w:?}");
    }
    println!(
        "Windows startup : {}",
        if autostart::is_enabled() {
            "Enabled"
        } else {
            "Disabled"
        }
    );

    let hid_devices = input::raw_hid::enumerate_hid_gamepads();
    let hid_store = RawHidStore::new();
    let probe_hwnd = create_message_window();
    if let Some(hwnd) = probe_hwnd {
        let _ = RawHidReceiver::register(hwnd);
        RAW_HID_STATE.with(|slot| {
            *slot.borrow_mut() = Some(RawHidThreadState {
                receiver: RawHidReceiver::new(hid_store.clone()),
                show_request: Arc::new(AtomicBool::new(false)),
                wake_ui: Arc::new(|| {}),
            });
        });

        let deadline = Instant::now() + std::time::Duration::from_millis(120);
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while Instant::now() < deadline {
                while PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                thread::sleep(std::time::Duration::from_millis(5));
            }
            DestroyWindow(hwnd);
        }
        RAW_HID_STATE.with(|slot| {
            *slot.borrow_mut() = None;
        });
    }

    let mut hub = InputHub::new(hid_store);
    let summary = hub.poll(Instant::now());
    let total_detected = summary.xinput_slots.len() + hid_devices.len();
    println!(
        "Controllers     : {} (XInput slots: {:?}, Raw HID: {})",
        total_detected.max(summary.connected_count),
        summary.xinput_slots,
        hid_devices.len()
    );
    for dev in &hid_devices {
        println!(
            "  HID device    : {} (VID={:04X} PID={:04X})",
            dev.profile, dev.vid, dev.pid
        );
    }
    println!(
        "Live state      : LX={:.3} LY={:.3} RX={:.3} RY={:.3} LT={:.3} RT={:.3} Buttons=0x{:04X}",
        summary.merged.lx,
        summary.merged.ly,
        summary.merged.rx,
        summary.merged.ry,
        summary.merged.lt,
        summary.merged.rt,
        summary.merged.buttons.0
    );
}

fn spawn_raw_hid_thread(
    store: RawHidStore,
    show_request: Arc<AtomicBool>,
    wake_ui: Arc<dyn Fn() + Send + Sync>,
) {
    thread::spawn(move || {
        let Some(hwnd) = create_message_window() else {
            return;
        };
        let _ = RawHidReceiver::register(hwnd);

        RAW_HID_STATE.with(|slot| {
            *slot.borrow_mut() = Some(RawHidThreadState {
                receiver: RawHidReceiver::new(store),
                show_request,
                wake_ui,
            });
        });

        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        RAW_HID_STATE.with(|slot| {
            *slot.borrow_mut() = None;
        });
        unsafe {
            DestroyWindow(hwnd);
        }
    });
}

fn create_message_window() -> Option<HWND> {
    let class_name: Vec<u16> = OsStr::new(MSG_WINDOW_CLASS)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let hinstance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(raw_hid_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            hinstance,
            null(),
        );

        if hwnd.is_null() { None } else { Some(hwnd) }
    }
}

fn notify_existing_instance_to_show() {
    let class_name: Vec<u16> = OsStr::new(MSG_WINDOW_CLASS)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowExW;
        let hwnd = FindWindowExW(HWND_MESSAGE, null_mut(), class_name.as_ptr(), null());
        let target = if hwnd.is_null() {
            FindWindowW(class_name.as_ptr(), null())
        } else {
            hwnd
        };
        if !target.is_null() {
            PostMessageW(target, WM_APP_SHOW_UI, 0, 0);
        }
    }
}

unsafe extern "system" fn raw_hid_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_INPUT => {
            RAW_HID_STATE.with(|slot| {
                if let Some(state) = slot.borrow_mut().as_mut() {
                    state.receiver.handle_wm_input(lparam as HRAWINPUT);
                }
            });
            0
        }
        WM_INPUT_DEVICE_CHANGE => {
            RAW_HID_STATE.with(|slot| {
                if let Some(state) = slot.borrow_mut().as_mut() {
                    state.receiver.handle_device_change(wparam, lparam as HANDLE);
                }
            });
            0
        }
        WM_APP_SHOW_UI => {
            RAW_HID_STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    state.show_request.store(true, Ordering::Release);
                    (state.wake_ui)();
                }
            });
            0
        }
        WM_DESTROY => {
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

struct SingleInstanceGuard {
    handle: HANDLE,
}

impl SingleInstanceGuard {
    fn acquire(name: &str) -> Option<Self> {
        let wide: Vec<u16> = OsStr::new(name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let handle = CreateMutexW(null(), 1, wide.as_ptr());
            if handle.is_null() {
                return None;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return None;
            }
            Some(Self { handle })
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}
