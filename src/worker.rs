use std::path::PathBuf;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, INFINITE, SetWaitableTimer,
    TIMER_ALL_ACCESS, WaitForSingleObject,
};

use crate::config::{self, Config};
use crate::cursor::{self, ComboDetector, CursorEngine};
use crate::i18n;
use crate::input::InputHub;
use crate::input::raw_hid::RawHidStore;
use crate::osd::{OsdKind, OsdToast};
use crate::output::OutputInjector;
use crate::state::{AppStatus, Buttons, LiveTelemetry, StatusSnapshot};

const UI_TELEMETRY_INTERVAL: Duration = Duration::from_millis(33);

pub enum WorkerCommand {
    TogglePause,
    SetPaused(bool),
    ApplyConfig { config: Config, persist: bool },
    ReloadConfig,
    Shutdown,
}

pub struct WorkerContext {
    pub config_path: PathBuf,
    pub initial_config: Config,
    pub raw_hid_store: RawHidStore,
    pub shared_status: Arc<Mutex<StatusSnapshot>>,
    pub shared_config: Arc<Mutex<Config>>,
    pub save_result: Arc<Mutex<Option<Result<(), String>>>>,
    pub ui_visible: Arc<AtomicBool>,
    pub osd: Option<OsdToast>,
    pub commands: Receiver<WorkerCommand>,
    pub wake_ui: Arc<dyn Fn() + Send + Sync>,
}

pub fn run_worker(ctx: WorkerContext) {
    let mut cfg = ctx.initial_config;
    let mut combo_mask = build_combo_mask(&cfg);

    let mut input_hub = InputHub::new(ctx.raw_hid_store);
    let mut cursor_engine = CursorEngine::new();
    let mut combo_detector = ComboDetector::new();
    let mut injector = OutputInjector::new();

    let mut manually_paused = false;
    let mut last_connected_count = 0usize;
    let mut was_active = false;
    let mut last_published: Option<StatusSnapshot> = None;
    let mut last_ui_push = Instant::now() - UI_TELEMETRY_INTERVAL;
    let mut last_tick = Instant::now();
    let timer = HighResSleeper::new();

    loop {
        let mut should_exit = false;
        while let Ok(cmd) = ctx.commands.try_recv() {
            match cmd {
                WorkerCommand::TogglePause => {
                    let now = Instant::now();
                    let next = !manually_paused;
                    apply_explicit_pause(
                        next,
                        last_connected_count > 0,
                        &mut manually_paused,
                        &cfg,
                        &mut input_hub,
                        ctx.osd.as_ref(),
                        now,
                    );
                }
                WorkerCommand::SetPaused(want_paused) => {
                    let now = Instant::now();
                    apply_explicit_pause(
                        want_paused,
                        last_connected_count > 0,
                        &mut manually_paused,
                        &cfg,
                        &mut input_hub,
                        ctx.osd.as_ref(),
                        now,
                    );
                }
                WorkerCommand::ApplyConfig { config: new_cfg, persist } => {
                    cfg = new_cfg.sanitize();
                    combo_mask = build_combo_mask(&cfg);
                    if let Ok(mut g) = ctx.shared_config.lock() {
                        *g = cfg.clone();
                    }
                    if persist {
                        let save_res = config::save_with_header(&ctx.config_path, &cfg)
                            .map_err(|e| e.to_string());
                        if let Ok(mut slot) = ctx.save_result.lock() {
                            *slot = Some(save_res);
                        }
                        (ctx.wake_ui)();
                    }
                }
                WorkerCommand::ReloadConfig => {
                    let (new_cfg, _warn) = config::load_or_create(&ctx.config_path);
                    cfg = new_cfg;
                    combo_mask = build_combo_mask(&cfg);
                    if let Ok(mut g) = ctx.shared_config.lock() {
                        *g = cfg.clone();
                    }
                    injector.release_all();
                    cursor_engine.reset();
                }
                WorkerCommand::Shutdown => {
                    should_exit = true;
                    break;
                }
            }
        }
        if should_exit {
            break;
        }

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f64();
        last_tick = now;

        let poll = input_hub.poll(now);
        last_connected_count = poll.connected_count;

        let hold_duration = Duration::from_millis(cfg.toggle.hold_ms);
        if poll.connected_count > 0 {
            if combo_detector.update(poll.merged.buttons, combo_mask, now, hold_duration) {
                let next = !manually_paused;
                apply_explicit_pause(
                    next,
                    true,
                    &mut manually_paused,
                    &cfg,
                    &mut input_hub,
                    ctx.osd.as_ref(),
                    now,
                );
                input_hub.rumble.tick(now, &poll.xinput_slots);
            }
        } else {
            combo_detector.update(Buttons::NONE, combo_mask, now, hold_duration);
        }

        let status = if poll.connected_count == 0 {
            AppStatus::NoController
        } else if manually_paused {
            AppStatus::ManuallyPaused
        } else {
            AppStatus::Active
        };

        let telemetry = compute_telemetry(&poll.merged, &cfg, poll.connected_count > 0);
        let snapshot = StatusSnapshot {
            status,
            manually_paused,
            connected_count: poll.connected_count,
            has_rumble: !poll.xinput_slots.is_empty(),
            telemetry,
        };

        let tray_changed = last_published
            .as_ref()
            .is_none_or(|prev| !prev.tray_eq(&snapshot));
        let panel_open = ctx.ui_visible.load(Ordering::Relaxed);
        let ui_telemetry_due = panel_open
            && now.duration_since(last_ui_push) >= UI_TELEMETRY_INTERVAL
            && last_published.as_ref() != Some(&snapshot);

        if tray_changed || ui_telemetry_due {
            if let Ok(mut guard) = ctx.shared_status.lock() {
                *guard = snapshot.clone();
            }
            last_published = Some(snapshot);
            last_ui_push = now;
            (ctx.wake_ui)();
        }

        if status == AppStatus::Active {
            was_active = true;
            let motion = cursor_engine.step_motion(&poll.merged, dt, &cfg);
            injector.move_mouse(motion.dx, motion.dy);
            injector.scroll_vertical(motion.scroll_v);
            injector.scroll_horizontal(motion.scroll_h);

            cursor_engine.step_buttons(
                poll.merged.buttons,
                now,
                &cfg,
                combo_mask,
                combo_detector.is_suppressing(),
                &mut injector,
            );
        } else if was_active {
            was_active = false;
            injector.release_all();
            cursor_engine.reset();
        }

        let sleep_ms = if status == AppStatus::Active || input_hub.rumble.is_active() {
            4
        } else if poll.connected_count > 0 {
            16
        } else {
            60
        };
        timer.sleep_ms(sleep_ms);
    }

    injector.release_all();
    input_hub.rumble.stop_all();
}

fn compute_telemetry(
    state: &crate::state::GamepadState,
    cfg: &Config,
    connected: bool,
) -> LiveTelemetry {
    if !connected {
        return LiveTelemetry::default();
    }

    let left_mag = (state.lx * state.lx + state.ly * state.ly).sqrt().clamp(0.0, 1.0);
    let right_mag = (state.rx * state.rx + state.ry * state.ry).sqrt().clamp(0.0, 1.0);
    let speed_scale = cursor::compute_speed_scale(state.lt, state.rt, &cfg.cursor);

    let (cx, cy) = cursor::apply_radial_curve(
        state.lx as f64,
        state.ly as f64,
        cfg.cursor.deadzone,
        cfg.cursor.response_curve,
    );
    let cursor_pps = ((cx * cx + cy * cy).sqrt() * cfg.cursor.base_speed_pps * speed_scale) as f32;

    let (sx, sy) = cursor::apply_radial_curve(
        state.rx as f64,
        state.ry as f64,
        cfg.scroll.deadzone,
        cfg.scroll.response_curve,
    );
    let scroll_precision = cursor::compute_precision_scale(state.lt, &cfg.cursor);
    let scroll_v = sy.abs() * cfg.scroll.vertical_speed_ticks * scroll_precision;
    let scroll_h = sx.abs() * cfg.scroll.horizontal_speed_ticks * scroll_precision;
    let scroll_tps = (scroll_v * scroll_v + scroll_h * scroll_h).sqrt() as f32;

    LiveTelemetry {
        left_mag,
        right_mag,
        lt: state.lt,
        rt: state.rt,
        cursor_pps,
        scroll_tps,
        speed_scale: speed_scale as f32,
        buttons: state.buttons,
    }
}

pub(crate) fn osd_message_for_toggle(
    want_paused: bool,
    connected: bool,
    lang: i18n::Language,
) -> (OsdKind, String) {
    let s = i18n::strings(lang);
    if want_paused {
        (OsdKind::Paused, s.home.mode_paused.clone())
    } else if connected {
        (OsdKind::Active, s.home.mode_active.clone())
    } else {
        (OsdKind::Disconnected, s.status.disconnected.clone())
    }
}

fn apply_explicit_pause(
    want_paused: bool,
    connected: bool,
    manually_paused: &mut bool,
    cfg: &Config,
    input_hub: &mut InputHub,
    osd: Option<&OsdToast>,
    now: Instant,
) {
    let changed = *manually_paused != want_paused;
    *manually_paused = want_paused;
    let became_active = !want_paused;

    if changed && cfg.toggle.osd_notification
        && let Some(toast) = osd
    {
        let (kind, label) = osd_message_for_toggle(want_paused, connected, cfg.language);
        toast.show(kind, label);
    }

    if cfg.toggle.rumble_feedback && cfg.toggle.rumble_strength > 0.0 {
        let slots = input_hub.active_xinput_slots();
        if !slots.is_empty() {
            if became_active {
                input_hub
                    .rumble
                    .trigger_enabled(now, cfg.toggle.rumble_strength);
            } else {
                input_hub
                    .rumble
                    .trigger_disabled(now, cfg.toggle.rumble_strength);
            }
        }
    }
}

fn build_combo_mask(cfg: &Config) -> Buttons {
    let mut mask = Buttons::NONE;
    for &id in &cfg.toggle.combo {
        mask.insert(id.to_flag());
    }
    mask
}

struct HighResSleeper {
    handle: HANDLE,
}

impl HighResSleeper {
    fn new() -> Self {
        let handle = unsafe {
            CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
        };
        Self { handle }
    }

    fn sleep_ms(&self, ms: u64) {
        if self.handle.is_null() {
            std::thread::sleep(Duration::from_millis(ms));
            return;
        }
        let due_time: i64 = -(ms as i64) * 10_000;
        let ok = unsafe { SetWaitableTimer(self.handle, &due_time, 0, None, null(), 0) };
        if ok != 0 {
            unsafe {
                WaitForSingleObject(self.handle, INFINITE);
            }
        } else {
            std::thread::sleep(Duration::from_millis(ms));
        }
    }
}

impl Drop for HighResSleeper {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn worker_reports_save_error_and_pause_state() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let unwritable_dir = std::env::temp_dir().join(format!(
            "ctm_worker_err_{}_{}",
            std::process::id(),
            nanos
        ));
        std::fs::create_dir_all(&unwritable_dir).expect("create temp dir");

        let shared_status = Arc::new(Mutex::new(StatusSnapshot::default()));
        let shared_config = Arc::new(Mutex::new(Config::default()));
        let save_result = Arc::new(Mutex::new(None::<Result<(), String>>));
        let ui_visible = Arc::new(AtomicBool::new(false));
        let wakes = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel();

        let wakes_clone = wakes.clone();
        let ctx = WorkerContext {
            config_path: unwritable_dir.clone(),
            initial_config: Config::default(),
            raw_hid_store: RawHidStore::new(),
            shared_status: shared_status.clone(),
            shared_config,
            save_result: save_result.clone(),
            ui_visible,
            osd: None,
            commands: rx,
            wake_ui: Arc::new(move || {
                wakes_clone.fetch_add(1, Ordering::Relaxed);
            }),
        };

        let handle = std::thread::spawn(move || run_worker(ctx));

        tx.send(WorkerCommand::ApplyConfig {
            config: Config::default(),
            persist: true,
        })
        .unwrap();

        tx.send(WorkerCommand::SetPaused(true)).unwrap();

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut saw_err = false;
        let mut saw_paused = false;
        while Instant::now() < deadline && (!saw_err || !saw_paused) {
            if let Ok(g) = save_result.lock()
                && matches!(g.as_ref(), Some(Err(_)))
            {
                saw_err = true;
            }
            if let Ok(g) = shared_status.lock()
                && g.manually_paused
            {
                saw_paused = true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        tx.send(WorkerCommand::Shutdown).unwrap();
        handle.join().expect("worker should exit cleanly");
        let _ = std::fs::remove_dir_all(&unwritable_dir);

        assert!(saw_err, "worker must report config save errors to UI");
        assert!(saw_paused, "worker must publish manually_paused=true");
        assert!(wakes.load(Ordering::Relaxed) > 0);
    }

    #[test]
    fn osd_toggle_message_distinguishes_disconnected_resume() {
        let tr = i18n::strings(i18n::Language::Tr);
        let (kind_disc, label_disc) = osd_message_for_toggle(false, false, i18n::Language::Tr);
        assert_eq!(kind_disc, OsdKind::Disconnected);
        assert_eq!(label_disc, tr.status.disconnected);

        let (kind_active, label_active) = osd_message_for_toggle(false, true, i18n::Language::Tr);
        assert_eq!(kind_active, OsdKind::Active);
        assert_eq!(label_active, tr.home.mode_active);

        let (kind_paused, label_paused) = osd_message_for_toggle(true, false, i18n::Language::Tr);
        assert_eq!(kind_paused, OsdKind::Paused);
        assert_eq!(label_paused, tr.home.mode_paused);
    }
}
