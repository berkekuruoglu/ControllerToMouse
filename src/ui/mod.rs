pub mod details;
pub mod home;
pub mod theme;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, ColorImage, ViewportCommand};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

use crate::autostart;
use crate::config::{self, Config, ConfigWarning};
use crate::i18n::{self, Language};
use crate::state::{AppStatus, Buttons, LiveTelemetry, StatusSnapshot};
use crate::tray::TrayController;
use crate::worker::WorkerCommand;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Cursor,
    Scroll,
    Bindings,
    System,
}

#[derive(Default)]
pub struct UiActions {
    pub navigate: Option<Page>,
    pub hide_to_tray: bool,
    pub set_paused: Option<bool>,
    pub preview_config: bool,
    pub commit_config: bool,
    pub reload_config: bool,
    pub open_config_file: bool,
    pub open_releases_page: bool,
    pub set_autostart: Option<bool>,
    pub resolve_banner: bool,
}

#[derive(Debug, Clone)]
pub struct DemoOptions {
    pub scenario: String,
    pub language: Language,
    pub screenshot_path: Option<PathBuf>,
    pub scale: Option<f32>,
}

pub struct PanelApp {
    page: Page,
    cfg: Config,
    config_path: PathBuf,
    autostart_on: bool,
    banner_error: Option<(String, Option<String>)>,
    quitting: bool,
    hidden_to_tray: bool,
    dwm_applied: bool,

    tray: Option<TrayController>,
    menu_rx: Option<Receiver<MenuEvent>>,
    tray_rx: Option<Receiver<TrayIconEvent>>,
    show_request: Arc<AtomicBool>,
    ui_visible: Arc<AtomicBool>,
    shared_status: Arc<Mutex<StatusSnapshot>>,
    save_result: Arc<Mutex<Option<Result<(), String>>>>,
    cmd_tx: Option<Sender<WorkerCommand>>,

    demo: Option<DemoOptions>,
    demo_snapshot: Option<StatusSnapshot>,
    screenshot_frames: u32,
    screenshot_requested: bool,
}

pub struct LiveAppWiring {
    pub tray: TrayController,
    pub menu_rx: Receiver<MenuEvent>,
    pub tray_rx: Receiver<TrayIconEvent>,
    pub show_request: Arc<AtomicBool>,
    pub ui_visible: Arc<AtomicBool>,
    pub shared_status: Arc<Mutex<StatusSnapshot>>,
    pub save_result: Arc<Mutex<Option<Result<(), String>>>>,
    pub cmd_tx: Sender<WorkerCommand>,
    pub config_path: PathBuf,
    pub initial_config: Config,
    pub config_warning: Option<ConfigWarning>,
    pub start_minimized: bool,
}

fn format_config_warning(warn: ConfigWarning, lang: Language) -> (String, Option<String>) {
    let s = i18n::strings(lang);
    let msg = match warn {
        ConfigWarning::Read => s.errors.config_read_failed.clone(),
        ConfigWarning::Empty => s.errors.config_empty.clone(),
        ConfigWarning::Parse => s.errors.config_parse_failed.clone(),
        ConfigWarning::Write => s.errors.config_write_failed.clone(),
    };
    (msg, Some(s.errors.action_reset_defaults.clone()))
}

impl PanelApp {
    pub fn new_live(cc: &eframe::CreationContext<'_>, w: LiveAppWiring) -> Self {
        theme::configure_context(&cc.egui_ctx);
        if w.start_minimized {
            w.ui_visible.store(false, Ordering::Relaxed);
            cc.egui_ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        } else {
            w.ui_visible.store(true, Ordering::Relaxed);
        }

        let banner_error = w
            .config_warning
            .map(|warn| format_config_warning(warn, w.initial_config.language));

        Self {
            page: Page::Home,
            cfg: w.initial_config,
            config_path: w.config_path,
            autostart_on: autostart::is_enabled(),
            banner_error,
            quitting: false,
            hidden_to_tray: w.start_minimized,
            dwm_applied: false,
            tray: Some(w.tray),
            menu_rx: Some(w.menu_rx),
            tray_rx: Some(w.tray_rx),
            show_request: w.show_request,
            ui_visible: w.ui_visible,
            shared_status: w.shared_status,
            save_result: w.save_result,
            cmd_tx: Some(w.cmd_tx),
            demo: None,
            demo_snapshot: None,
            screenshot_frames: 0,
            screenshot_requested: false,
        }
    }

    pub fn new_demo(cc: &eframe::CreationContext<'_>, demo: DemoOptions) -> Self {
        theme::configure_context(&cc.egui_ctx);
        if let Some(scale) = demo.scale {
            cc.egui_ctx.set_zoom_factor(scale);
        }

        let cfg = Config {
            language: demo.language,
            ..Default::default()
        };
        let s = i18n::strings(cfg.language);
        let mut page = Page::Home;
        let mut banner_error = None;

        let snap = match demo.scenario.as_str() {
            "active" => StatusSnapshot {
                status: AppStatus::Active,
                manually_paused: false,
                connected_count: 1,
                has_rumble: true,
                telemetry: LiveTelemetry {
                    left_mag: 0.62,
                    right_mag: 0.08,
                    lt: 0.0,
                    rt: 0.35,
                    cursor_pps: 645.0,
                    scroll_tps: 0.0,
                    speed_scale: 1.4,
                    buttons: Buttons::SOUTH,
                },
            },
            "paused" => StatusSnapshot {
                status: AppStatus::ManuallyPaused,
                manually_paused: true,
                connected_count: 1,
                has_rumble: true,
                telemetry: LiveTelemetry {
                    speed_scale: 1.0,
                    ..Default::default()
                },
            },
            "disconnected" => StatusSnapshot {
                status: AppStatus::NoController,
                manually_paused: false,
                connected_count: 0,
                has_rumble: false,
                telemetry: LiveTelemetry::default(),
            },
            "error" => {
                banner_error = Some((
                    s.errors.config_read_failed.clone(),
                    Some(s.errors.action_reset_defaults.clone()),
                ));
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        left_mag: 0.32,
                        right_mag: 0.0,
                        speed_scale: 1.0,
                        cursor_pps: 180.0,
                        ..Default::default()
                    },
                }
            }
            "parse-error" => {
                banner_error = Some((
                    s.errors.config_parse_failed.clone(),
                    Some(s.errors.action_reset_defaults.clone()),
                ));
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        left_mag: 0.32,
                        right_mag: 0.0,
                        speed_scale: 1.0,
                        cursor_pps: 180.0,
                        ..Default::default()
                    },
                }
            }
            "empty-error" => {
                banner_error = Some((
                    s.errors.config_empty.clone(),
                    Some(s.errors.action_reset_defaults.clone()),
                ));
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        left_mag: 0.32,
                        right_mag: 0.0,
                        speed_scale: 1.0,
                        cursor_pps: 180.0,
                        ..Default::default()
                    },
                }
            }
            "cursor" => {
                page = Page::Cursor;
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        left_mag: 0.58,
                        lt: 0.0,
                        rt: 0.45,
                        cursor_pps: 590.0,
                        speed_scale: 1.5,
                        ..Default::default()
                    },
                }
            }
            "scroll" => {
                page = Page::Scroll;
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        right_mag: 0.46,
                        scroll_tps: 7.0,
                        speed_scale: 1.0,
                        ..Default::default()
                    },
                }
            }
            "bindings" => {
                page = Page::Bindings;
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        speed_scale: 1.0,
                        buttons: Buttons::SOUTH,
                        ..Default::default()
                    },
                }
            }
            "system" => {
                page = Page::System;
                StatusSnapshot {
                    status: AppStatus::Active,
                    manually_paused: false,
                    connected_count: 1,
                    has_rumble: true,
                    telemetry: LiveTelemetry {
                        speed_scale: 1.0,
                        ..Default::default()
                    },
                }
            }
            _ => StatusSnapshot {
                status: AppStatus::Active,
                manually_paused: false,
                connected_count: 1,
                has_rumble: true,
                telemetry: LiveTelemetry {
                    left_mag: 0.52,
                    right_mag: 0.25,
                    cursor_pps: 420.0,
                    scroll_tps: 4.0,
                    speed_scale: 1.0,
                    ..Default::default()
                },
            },
        };

        Self {
            page,
            cfg,
            config_path: PathBuf::from(r"C:\Users\user\AppData\Roaming\ControllerToMouse\config.toml"),
            autostart_on: true,
            banner_error,
            quitting: false,
            hidden_to_tray: false,
            dwm_applied: false,
            tray: None,
            menu_rx: None,
            tray_rx: None,
            show_request: Arc::new(AtomicBool::new(false)),
            ui_visible: Arc::new(AtomicBool::new(true)),
            shared_status: Arc::new(Mutex::new(snap.clone())),
            save_result: Arc::new(Mutex::new(None)),
            cmd_tx: None,
            demo: Some(demo),
            demo_snapshot: Some(snap),
            screenshot_frames: 0,
            screenshot_requested: false,
        }
    }

    fn hide_window_to_tray(&mut self, ctx: &egui::Context) {
        self.hidden_to_tray = true;
        self.ui_visible.store(false, Ordering::Relaxed);
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    }

    fn show_and_focus_window(&mut self, ctx: &egui::Context) {
        self.hidden_to_tray = false;
        self.ui_visible.store(true, Ordering::Relaxed);
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn current_snapshot(&self) -> StatusSnapshot {
        if let Some(ref s) = self.demo_snapshot {
            return s.clone();
        }
        self.shared_status
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    fn handle_tray_events(&mut self, ctx: &egui::Context) {
        if self.show_request.swap(false, Ordering::AcqRel) {
            self.show_and_focus_window(ctx);
        }

        let mut open_requested = false;
        if let Some(ref rx) = self.tray_rx {
            while let Ok(ev) = rx.try_recv() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = ev
                {
                    open_requested = true;
                }
            }
        }
        if open_requested {
            self.show_and_focus_window(ctx);
        }

        let mut menu_events = Vec::new();
        if let Some(ref rx) = self.menu_rx {
            while let Ok(ev) = rx.try_recv() {
                menu_events.push(ev);
            }
        }

        for ev in menu_events {
            let Some(ref tray) = self.tray else {
                break;
            };
            if ev.id == tray.ids.open_panel {
                self.show_and_focus_window(ctx);
            } else if ev.id == tray.ids.toggle {
                if let Some(ref tx) = self.cmd_tx {
                    let _ = tx.send(WorkerCommand::TogglePause);
                }
            } else if ev.id == tray.ids.open_config {
                let _ = config::load_or_create(&self.config_path);
                autostart::open_file_in_editor(&self.config_path);
            } else if ev.id == tray.ids.reload_config {
                self.reload_from_disk();
            } else if ev.id == tray.ids.autostart {
                let want = tray.autostart_checked();
                self.apply_autostart(want);
            } else if ev.id == tray.ids.quit {
                self.quitting = true;
                if let Some(ref tx) = self.cmd_tx {
                    let _ = tx.send(WorkerCommand::Shutdown);
                }
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }

        let snap = self.current_snapshot();
        if let Some(ref mut tray) = self.tray {
            let s = i18n::strings(self.cfg.language);
            let combo = home::format_combo(&self.cfg.toggle.combo, &s.home.combo_off);
            tray.update_locale_and_combo(self.cfg.language, combo);
            tray.update_status(&snap);
        }
    }

    fn reload_from_disk(&mut self) {
        let (loaded, warn) = config::load_or_create(&self.config_path);
        self.cfg = loaded;
        self.banner_error = warn.map(|w| format_config_warning(w, self.cfg.language));
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(WorkerCommand::ReloadConfig);
        }
    }

    fn apply_autostart(&mut self, enable: bool) {
        let s = i18n::strings(self.cfg.language);
        match autostart::set_enabled(enable) {
            Ok(()) => {
                self.autostart_on = enable;
                if let Some(ref tray) = self.tray {
                    tray.set_autostart_checked(enable);
                }
                if self
                    .banner_error
                    .as_ref()
                    .is_some_and(|(_, act)| act.as_deref() == Some(s.errors.action_dismiss.as_str()))
                {
                    self.banner_error = None;
                }
            }
            Err(err) => {
                let real = autostart::is_enabled();
                self.autostart_on = real;
                if let Some(ref tray) = self.tray {
                    tray.set_autostart_checked(real);
                }
                self.banner_error = Some((
                    s.errors.autostart_failed.replace("{err}", &err),
                    Some(s.errors.action_dismiss.clone()),
                ));
            }
        }
    }

    fn poll_save_result(&mut self) {
        let result = self.save_result.lock().ok().and_then(|mut g| g.take());
        let Some(result) = result else {
            return;
        };
        let s = i18n::strings(self.cfg.language);
        match result {
            Ok(()) => {
                if self
                    .banner_error
                    .as_ref()
                    .is_some_and(|(_, act)| act.as_deref() == Some(s.errors.action_dismiss.as_str()))
                {
                    self.banner_error = None;
                }
            }
            Err(err) => {
                self.banner_error = Some((
                    s.errors.config_save_failed.replace("{err}", &err),
                    Some(s.errors.action_dismiss.clone()),
                ));
            }
        }
    }

    fn apply_ui_actions(&mut self, ctx: &egui::Context, actions: UiActions) {
        if let Some(next_page) = actions.navigate {
            self.page = next_page;
        }
        if actions.hide_to_tray {
            if self.demo.is_some() {
                self.quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                self.hide_window_to_tray(ctx);
            }
        }
        if let Some(want_paused) = actions.set_paused {
            if let Some(ref mut demo_snap) = self.demo_snapshot {
                demo_snap.manually_paused = want_paused;
                demo_snap.status = if want_paused {
                    AppStatus::ManuallyPaused
                } else {
                    AppStatus::Active
                };
            }
            if let Some(ref tx) = self.cmd_tx {
                let _ = tx.send(WorkerCommand::SetPaused(want_paused));
            }
        }
        if actions.commit_config {
            self.cfg = self.cfg.clone().sanitize();
            if let Some(ref tx) = self.cmd_tx {
                let _ = tx.send(WorkerCommand::ApplyConfig {
                    config: self.cfg.clone(),
                    persist: true,
                });
            }
        } else if actions.preview_config
            && let Some(ref tx) = self.cmd_tx
        {
            let _ = tx.send(WorkerCommand::ApplyConfig {
                config: self.cfg.clone(),
                persist: false,
            });
        }
        if actions.reload_config {
            self.reload_from_disk();
        }
        if actions.open_config_file {
            let _ = config::load_or_create(&self.config_path);
            autostart::open_file_in_editor(&self.config_path);
        }
        if actions.open_releases_page {
            autostart::open_url("https://github.com/berkekuruoglu/ControllerToMouse/releases");
        }
        if let Some(want) = actions.set_autostart {
            if self.demo.is_some() {
                self.autostart_on = want;
            } else {
                self.apply_autostart(want);
            }
        }
        if actions.resolve_banner {
            let s = i18n::strings(self.cfg.language);
            let reset_cfg = self
                .banner_error
                .as_ref()
                .and_then(|(_, act)| act.as_deref())
                == Some(s.errors.action_reset_defaults.as_str());
            if reset_cfg {
                let keep_lang = self.cfg.language;
                self.cfg = Config::default();
                self.cfg.language = keep_lang;
                if let Some(ref tx) = self.cmd_tx {
                    let _ = tx.send(WorkerCommand::ApplyConfig {
                        config: self.cfg.clone(),
                        persist: true,
                    });
                }
            }
            self.banner_error = None;
        }
    }

    fn handle_screenshot_capture(&mut self, ctx: &egui::Context) {
        let Some(ref demo) = self.demo else {
            return;
        };
        let Some(path) = demo.screenshot_path.clone() else {
            return;
        };

        let captured: Option<Arc<ColorImage>> = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });

        if let Some(img) = captured {
            let _ = write_rgba_png(&path, &img);
            self.quitting = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        self.screenshot_frames += 1;
        if !self.screenshot_requested && self.screenshot_frames >= 4 {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
        ctx.request_repaint();
    }
}

impl eframe::App for PanelApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.demo.is_none() && !self.quitting && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide_window_to_tray(ctx);
        }

        if self.demo.is_none() {
            let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            let active_ui = !self.hidden_to_tray && !is_minimized;
            self.ui_visible.store(active_ui, Ordering::Relaxed);
        }

        self.poll_save_result();
        self.handle_tray_events(ctx);
        self.handle_screenshot_capture(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if !self.dwm_applied
            && self.ui_visible.load(Ordering::Relaxed)
            && let Some(hwnd) = frame_hwnd(frame)
        {
            theme::apply_windows11_dwm_chrome(hwnd);
            self.dwm_applied = true;
        }

        theme::handle_window_resize_borders(&ctx);

        if self.page != Page::Home {
            let back_pressed = ctx.input(|i| {
                i.key_pressed(egui::Key::Escape)
                    || i.pointer.button_clicked(egui::PointerButton::Extra1)
            });
            if back_pressed {
                self.page = Page::Home;
            }
        }

        let snap = self.current_snapshot();
        let mut actions = UiActions::default();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG_BASE))
            .show(ui, |ui| match self.page {
                Page::Home => home::show_home(
                    ui,
                    &snap,
                    &mut self.cfg,
                    &mut self.autostart_on,
                    &self.banner_error,
                    &mut actions,
                ),
                page => details::show_detail_page(
                    ui,
                    page,
                    &snap,
                    &mut self.cfg,
                    &self.config_path,
                    &self.banner_error,
                    &mut actions,
                ),
            });

        self.apply_ui_actions(&ctx, actions);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(WorkerCommand::Shutdown);
        }
    }
}

fn frame_hwnd(frame: &eframe::Frame) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

fn write_rgba_png(path: &std::path::Path, image: &ColorImage) -> std::io::Result<()> {
    let w = image.size[0] as u32;
    let h = image.size[1] as u32;
    let mut raw = Vec::with_capacity((w as usize * 4 + 1) * h as usize);
    for y in 0..h as usize {
        raw.push(0u8);
        for x in 0..w as usize {
            let px = image.pixels[y * w as usize + x];
            raw.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
        }
    }

    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut pos = 0;
    while pos < raw.len() {
        let len = (raw.len() - pos).min(65535);
        let is_final = if pos + len >= raw.len() { 1u8 } else { 0u8 };
        zlib.push(is_final);
        let l16 = len as u16;
        let nl16 = !l16;
        zlib.extend_from_slice(&l16.to_le_bytes());
        zlib.extend_from_slice(&nl16.to_le_bytes());
        zlib.extend_from_slice(&raw[pos..pos + len]);
        pos += len;
    }
    let adler = adler32(&raw);
    zlib.extend_from_slice(&adler.to_be_bytes());

    let mut out = Vec::with_capacity(zlib.len() + 128);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &zlib);
    write_png_chunk(&mut out, b"IEND", &[]);

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, out)
}

fn write_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in chunk_type.iter().chain(data.iter()) {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
