use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::config::{Config, CursorConfig};
use crate::output::ActionSink;
use crate::state::{Action, ButtonId, Buttons, GamepadState};

pub const COMBO_CHORD_WINDOW: Duration = Duration::from_millis(300);

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MotionOutput {
    pub dx: i32,
    pub dy: i32,
    pub scroll_v: i32,
    pub scroll_h: i32,
}

pub fn apply_radial_curve(x: f64, y: f64, deadzone: f64, curve: f64) -> (f64, f64) {
    let mag = (x * x + y * y).sqrt();
    if mag <= deadzone || mag <= f64::EPSILON {
        return (0.0, 0.0);
    }

    let denom = (1.0 - deadzone).max(0.001);
    let norm = ((mag - deadzone) / denom).clamp(0.0, 1.0);
    let shaped = norm.powf(curve);

    let nx = x / mag;
    let ny = y / mag;
    (nx * shaped, ny * shaped)
}

pub fn compute_precision_scale(lt: f32, cfg: &CursorConfig) -> f64 {
    let dz = cfg.trigger_deadzone;
    let denom = (1.0 - dz).max(0.001);
    let lt_norm = (((lt as f64) - dz) / denom).clamp(0.0, 1.0);
    1.0 - lt_norm * (1.0 - cfg.precision_min_scale)
}

pub fn compute_speed_scale(lt: f32, rt: f32, cfg: &CursorConfig) -> f64 {
    let dz = cfg.trigger_deadzone;
    let denom = (1.0 - dz).max(0.001);

    let rt_norm = (((rt as f64) - dz) / denom).clamp(0.0, 1.0);

    let precision_factor = compute_precision_scale(lt, cfg);
    let turbo_factor = 1.0 + rt_norm * (cfg.turbo_max_scale - 1.0);

    precision_factor * turbo_factor
}

pub struct CursorEngine {
    cursor_rem_x: f64,
    cursor_rem_y: f64,
    scroll_rem_v: f64,
    scroll_rem_h: f64,
    active_actions: HashSet<Action>,
    repeat_next_at: HashMap<Action, Instant>,
    pending_combo_presses: HashMap<ButtonId, Instant>,
}

impl Default for CursorEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CursorEngine {
    pub fn new() -> Self {
        Self {
            cursor_rem_x: 0.0,
            cursor_rem_y: 0.0,
            scroll_rem_v: 0.0,
            scroll_rem_h: 0.0,
            active_actions: HashSet::new(),
            repeat_next_at: HashMap::new(),
            pending_combo_presses: HashMap::new(),
        }
    }

    pub fn reset(&mut self) {
        self.cursor_rem_x = 0.0;
        self.cursor_rem_y = 0.0;
        self.scroll_rem_v = 0.0;
        self.scroll_rem_h = 0.0;
        self.active_actions.clear();
        self.repeat_next_at.clear();
        self.pending_combo_presses.clear();
    }

    pub fn step_motion(&mut self, state: &GamepadState, dt_secs: f64, cfg: &Config) -> MotionOutput {
        let dt = dt_secs.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return MotionOutput::default();
        }

        let (mut cx, mut cy) = apply_radial_curve(
            state.lx as f64,
            state.ly as f64,
            cfg.cursor.deadzone,
            cfg.cursor.response_curve,
        );

        cy = -cy;
        if cfg.cursor.invert_x {
            cx = -cx;
        }
        if cfg.cursor.invert_y {
            cy = -cy;
        }

        let (dx, dy) = if cx == 0.0 && cy == 0.0 {
            self.cursor_rem_x = 0.0;
            self.cursor_rem_y = 0.0;
            (0, 0)
        } else {
            let speed = cfg.cursor.base_speed_pps * compute_speed_scale(state.lt, state.rt, &cfg.cursor);
            let dx = accumulate_step(cx * speed * dt, &mut self.cursor_rem_x);
            let dy = accumulate_step(cy * speed * dt, &mut self.cursor_rem_y);
            (dx, dy)
        };

        let (mut sx, mut sy) = apply_radial_curve(
            state.rx as f64,
            state.ry as f64,
            cfg.scroll.deadzone,
            cfg.scroll.response_curve,
        );

        if cfg.scroll.invert_vertical {
            sy = -sy;
        }
        if cfg.scroll.invert_horizontal {
            sx = -sx;
        }

        let (scroll_h, scroll_v) = if sx == 0.0 && sy == 0.0 {
            self.scroll_rem_h = 0.0;
            self.scroll_rem_v = 0.0;
            (0, 0)
        } else {
            let precision = compute_precision_scale(state.lt, &cfg.cursor);
            let sh = accumulate_step(
                sx * cfg.scroll.horizontal_speed_ticks * precision * dt,
                &mut self.scroll_rem_h,
            );
            let sv = accumulate_step(
                sy * cfg.scroll.vertical_speed_ticks * precision * dt,
                &mut self.scroll_rem_v,
            );
            (sh, sv)
        };

        MotionOutput {
            dx,
            dy,
            scroll_v,
            scroll_h,
        }
    }

    pub fn step_buttons<S: ActionSink>(
        &mut self,
        buttons: Buttons,
        now: Instant,
        cfg: &Config,
        combo_mask: Buttons,
        suppress_combo: bool,
        injector: &mut S,
    ) {
        let defer_combo_members = combo_mask.0.count_ones() >= 2;
        if suppress_combo || !defer_combo_members {
            self.pending_combo_presses.clear();
        }

        let mut desired = HashSet::new();
        let mut quick_taps = Vec::new();

        for &(id, flag) in Buttons::ALL_NAMED {
            let is_down = buttons.contains(flag);
            let is_combo_member = combo_mask.contains(flag);
            let action = cfg.bindings.action_for(id);

            if suppress_combo && is_combo_member {
                continue;
            }

            if defer_combo_members && is_combo_member {
                if action == Action::None {
                    self.pending_combo_presses.remove(&id);
                    continue;
                }
                if is_down {
                    if self.active_actions.contains(&action) {
                        desired.insert(action);
                    } else {
                        let started = *self.pending_combo_presses.entry(id).or_insert(now);
                        if now.duration_since(started) >= COMBO_CHORD_WINDOW {
                            self.pending_combo_presses.remove(&id);
                            desired.insert(action);
                        }
                    }
                } else if self.pending_combo_presses.remove(&id).is_some() {
                    quick_taps.push(action);
                }
                continue;
            }

            if is_down && action != Action::None {
                desired.insert(action);
            }
        }

        let released: Vec<Action> = self
            .active_actions
            .difference(&desired)
            .copied()
            .collect();
        for action in released {
            self.active_actions.remove(&action);
            self.repeat_next_at.remove(&action);
            injector.release(action);
        }

        let initial_delay = Duration::from_millis(cfg.repeat.initial_delay_ms);
        let repeat_interval = Duration::from_millis(cfg.repeat.repeat_interval_ms);

        let newly_pressed: Vec<Action> = desired
            .difference(&self.active_actions)
            .copied()
            .collect();
        for action in newly_pressed {
            self.active_actions.insert(action);
            injector.press(action);
            if action.supports_repeat() {
                self.repeat_next_at.insert(action, now + initial_delay);
            }
        }

        for action in quick_taps {
            if !self.active_actions.contains(&action) {
                injector.press(action);
                injector.release(action);
            }
        }

        for (&action, next_at) in &mut self.repeat_next_at {
            if now >= *next_at {
                injector.repeat_key(action);
                *next_at = now + repeat_interval;
            }
        }
    }
}

#[inline]
fn accumulate_step(delta: f64, remainder: &mut f64) -> i32 {
    let total = delta + *remainder;
    let whole = total.trunc();
    *remainder = total - whole;
    whole as i32
}

pub struct ComboDetector {
    latched: bool,
    holding_since: Option<Instant>,
    suppress_until_clear: bool,
}

impl ComboDetector {
    pub fn new() -> Self {
        Self {
            latched: false,
            holding_since: None,
            suppress_until_clear: false,
        }
    }

    pub fn update(
        &mut self,
        buttons: Buttons,
        combo_mask: Buttons,
        now: Instant,
        hold_duration: Duration,
    ) -> bool {
        if combo_mask.is_empty() {
            self.latched = false;
            self.holding_since = None;
            self.suppress_until_clear = false;
            return false;
        }

        if buttons.contains(combo_mask) {
            self.suppress_until_clear = true;
            if self.latched {
                return false;
            }
            if hold_duration.is_zero() {
                self.latched = true;
                self.holding_since = None;
                return true;
            }
            let started = *self.holding_since.get_or_insert(now);
            if now.duration_since(started) >= hold_duration {
                self.latched = true;
                self.holding_since = None;
                return true;
            }
            return false;
        }

        self.latched = false;
        self.holding_since = None;
        if (buttons.0 & combo_mask.0) == 0 {
            self.suppress_until_clear = false;
        }
        false
    }

    pub fn is_suppressing(&self) -> bool {
        self.suppress_until_clear
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radial_deadzone_filters_center_noise() {
        assert_eq!(apply_radial_curve(0.05, 0.05, 0.14, 2.0), (0.0, 0.0));
        let (x, y) = apply_radial_curve(1.0, 0.0, 0.14, 2.0);
        assert!((x - 1.0).abs() < 1e-6);
        assert!(y.abs() < 1e-6);
    }

    #[test]
    fn power_curve_gives_finer_control_near_center() {
        let (mid_lin, _) = apply_radial_curve(0.5, 0.0, 0.0, 1.0);
        let (mid_pow, _) = apply_radial_curve(0.5, 0.0, 0.0, 2.0);
        assert!((mid_lin - 0.5).abs() < 1e-6);
        assert!((mid_pow - 0.25).abs() < 1e-6);
    }

    #[test]
    fn continuous_trigger_scaling_works() {
        let cfg = CursorConfig::default();
        let neutral = compute_speed_scale(0.0, 0.0, &cfg);
        assert!((neutral - 1.0).abs() < 1e-6);

        let full_lt = compute_speed_scale(1.0, 0.0, &cfg);
        assert!((full_lt - cfg.precision_min_scale).abs() < 1e-6);

        let full_rt = compute_speed_scale(0.0, 1.0, &cfg);
        assert!((full_rt - cfg.turbo_max_scale).abs() < 1e-6);

        let half_rt = compute_speed_scale(0.0, 0.54, &cfg);
        assert!(half_rt > 1.0 && half_rt < cfg.turbo_max_scale);
    }

    #[test]
    fn fractional_remainder_accumulates_smoothly() {
        let mut engine = CursorEngine::new();
        let mut cfg = Config::default();
        cfg.cursor.deadzone = 0.0;
        cfg.cursor.response_curve = 1.0;
        cfg.cursor.base_speed_pps = 100.0;

        let state = GamepadState {
            lx: 1.0,
            ly: 0.0,
            ..Default::default()
        };

        let mut total_dx = 0;
        for _ in 0..10 {
            let out = engine.step_motion(&state, 0.004, &cfg);
            total_dx += out.dx;
        }
        assert_eq!(total_dx, 4);
    }

    #[test]
    fn stick_up_maps_to_negative_screen_y() {
        let mut engine = CursorEngine::new();
        let mut cfg = Config::default();
        cfg.cursor.deadzone = 0.0;
        cfg.cursor.response_curve = 1.0;
        cfg.cursor.base_speed_pps = 1000.0;

        let state = GamepadState {
            ly: 1.0,
            ..Default::default()
        };
        let out = engine.step_motion(&state, 0.01, &cfg);
        assert_eq!(out.dy, -10);
    }

    #[test]
    fn left_trigger_slows_down_scroll_smoothly() {
        let mut cfg = Config::default();
        cfg.scroll.deadzone = 0.0;
        cfg.scroll.response_curve = 1.0;
        cfg.scroll.vertical_speed_ticks = 20.0;
        cfg.cursor.precision_min_scale = 0.25;

        let mut normal_engine = CursorEngine::new();
        let mut slow_engine = CursorEngine::new();

        let normal_state = GamepadState {
            ry: 1.0,
            lt: 0.0,
            ..Default::default()
        };
        let slow_state = GamepadState {
            ry: 1.0,
            lt: 1.0,
            ..Default::default()
        };

        let mut normal_ticks = 0;
        let mut slow_ticks = 0;
        for _ in 0..20 {
            normal_ticks += normal_engine.step_motion(&normal_state, 0.05, &cfg).scroll_v;
            slow_ticks += slow_engine.step_motion(&slow_state, 0.05, &cfg).scroll_v;
        }
        assert_eq!(normal_ticks, 20);
        assert_eq!(slow_ticks, 5);
    }

    #[test]
    fn combo_detector_triggers_once_per_press() {
        let mut det = ComboDetector::new();
        let combo = Buttons::L3.union(Buttons::R3);
        let t0 = Instant::now();
        assert!(!det.update(Buttons::L3, combo, t0, Duration::ZERO));
        assert!(!det.is_suppressing());
        assert!(det.update(combo, combo, t0, Duration::ZERO));
        assert!(det.is_suppressing());
        assert!(!det.update(combo, combo, t0, Duration::ZERO));
        assert!(!det.update(Buttons::L3, combo, t0, Duration::ZERO));
        assert!(det.is_suppressing());
        assert!(!det.update(Buttons::NONE, combo, t0, Duration::ZERO));
        assert!(!det.is_suppressing());
        assert!(det.update(combo, combo, t0, Duration::ZERO));
    }

    #[test]
    fn combo_detector_hold_duration_waits_and_cancels_on_early_release() {
        let mut det = ComboDetector::new();
        let combo = Buttons::L3.union(Buttons::R3);
        let hold = Duration::from_millis(1000);
        let t0 = Instant::now();

        assert!(!det.update(combo, combo, t0, hold));
        assert!(det.is_suppressing());
        assert!(!det.update(combo, combo, t0 + Duration::from_millis(500), hold));
        assert!(!det.update(Buttons::L3, combo, t0 + Duration::from_millis(600), hold));
        assert!(!det.update(Buttons::NONE, combo, t0 + Duration::from_millis(650), hold));
        assert!(!det.is_suppressing());

        let t1 = t0 + Duration::from_millis(1000);
        assert!(!det.update(combo, combo, t1, hold));
        assert!(!det.update(combo, combo, t1 + Duration::from_millis(999), hold));
        assert!(det.update(combo, combo, t1 + Duration::from_millis(1000), hold));
        assert!(!det.update(combo, combo, t1 + Duration::from_millis(2500), hold));
        assert!(!det.update(Buttons::NONE, combo, t1 + Duration::from_millis(2600), hold));
        assert!(!det.is_suppressing());
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum SinkEvent {
        Press(Action),
        Repeat(Action),
        Release(Action),
    }

    #[derive(Default)]
    struct MockSink {
        events: Vec<SinkEvent>,
    }

    impl ActionSink for MockSink {
        fn press(&mut self, action: Action) {
            self.events.push(SinkEvent::Press(action));
        }
        fn repeat_key(&mut self, action: Action) {
            self.events.push(SinkEvent::Repeat(action));
        }
        fn release(&mut self, action: Action) {
            self.events.push(SinkEvent::Release(action));
        }
    }

    #[test]
    fn lb_rb_combo_pause_and_resume_leak_zero_clicks() {
        let mut cfg = Config::default();
        cfg.toggle.combo = vec![ButtonId::Lb, ButtonId::Rb];
        let combo = Buttons::LB.union(Buttons::RB);

        let mut engine = CursorEngine::new();
        let mut det = ComboDetector::new();
        let mut sink = MockSink::default();
        let t0 = Instant::now();

        assert!(!det.update(Buttons::LB, combo, t0, Duration::ZERO));
        engine.step_buttons(Buttons::LB, t0, &cfg, combo, det.is_suppressing(), &mut sink);
        assert!(sink.events.is_empty());

        let t_mid = t0 + Duration::from_millis(250);
        engine.step_buttons(Buttons::LB, t_mid, &cfg, combo, det.is_suppressing(), &mut sink);
        assert!(sink.events.is_empty());

        assert!(det.update(combo, combo, t_mid, Duration::ZERO));
        engine.reset();
        assert!(sink.events.is_empty());

        let _ = det.update(Buttons::RB, combo, t_mid + Duration::from_millis(40), Duration::ZERO);
        let _ = det.update(Buttons::NONE, combo, t_mid + Duration::from_millis(60), Duration::ZERO);
        assert!(!det.is_suppressing());

        let t2 = t0 + Duration::from_millis(500);
        assert!(det.update(combo, combo, t2, Duration::ZERO));
        assert!(det.is_suppressing());
        engine.step_buttons(combo, t2, &cfg, combo, det.is_suppressing(), &mut sink);

        let t3 = t2 + Duration::from_millis(100);
        assert!(!det.update(Buttons::RB, combo, t3, Duration::ZERO));
        assert!(det.is_suppressing());
        engine.step_buttons(Buttons::RB, t3, &cfg, combo, det.is_suppressing(), &mut sink);

        let t4 = t3 + Duration::from_millis(30);
        assert!(!det.update(Buttons::NONE, combo, t4, Duration::ZERO));
        assert!(!det.is_suppressing());
        engine.step_buttons(Buttons::NONE, t4, &cfg, combo, det.is_suppressing(), &mut sink);

        assert!(
            sink.events.is_empty(),
            "LB+RB toggle leaked unintended events: {:?}",
            sink.events
        );
    }

    #[test]
    fn lb_rb_hold_to_toggle_leaks_zero_clicks_while_holding() {
        let mut cfg = Config::default();
        cfg.toggle.combo = vec![ButtonId::Lb, ButtonId::Rb];
        let hold = Duration::from_millis(500);
        let combo = Buttons::LB.union(Buttons::RB);

        let mut engine = CursorEngine::new();
        let mut det = ComboDetector::new();
        let mut sink = MockSink::default();
        let t0 = Instant::now();

        assert!(!det.update(Buttons::LB, combo, t0, hold));
        engine.step_buttons(Buttons::LB, t0, &cfg, combo, det.is_suppressing(), &mut sink);

        let t1 = t0 + Duration::from_millis(20);
        assert!(!det.update(combo, combo, t1, hold));
        engine.step_buttons(combo, t1, &cfg, combo, det.is_suppressing(), &mut sink);

        let t2 = t1 + Duration::from_millis(300);
        assert!(!det.update(combo, combo, t2, hold));
        engine.step_buttons(combo, t2, &cfg, combo, det.is_suppressing(), &mut sink);

        let t3 = t1 + Duration::from_millis(500);
        assert!(det.update(combo, combo, t3, hold));
        engine.reset();

        assert!(sink.events.is_empty());
    }

    #[test]
    fn start_back_combo_leaks_zero_escape_keys() {
        let mut cfg = Config::default();
        cfg.toggle.combo = vec![ButtonId::Start, ButtonId::Back];
        let combo = Buttons::START.union(Buttons::BACK);

        let mut engine = CursorEngine::new();
        let mut det = ComboDetector::new();
        let mut sink = MockSink::default();
        let t0 = Instant::now();

        assert!(!det.update(Buttons::BACK, combo, t0, Duration::ZERO));
        engine.step_buttons(Buttons::BACK, t0, &cfg, combo, det.is_suppressing(), &mut sink);
        assert!(det.update(combo, combo, t0 + Duration::from_millis(30), Duration::ZERO));
        engine.reset();
        assert!(sink.events.is_empty());
    }

    #[test]
    fn single_combo_member_tap_and_hold_still_work() {
        let mut cfg = Config::default();
        cfg.toggle.combo = vec![ButtonId::Lb, ButtonId::Rb];
        let combo = Buttons::LB.union(Buttons::RB);

        let mut engine = CursorEngine::new();
        let mut sink = MockSink::default();
        let t0 = Instant::now();

        engine.step_buttons(Buttons::LB, t0, &cfg, combo, false, &mut sink);
        assert!(sink.events.is_empty());
        engine.step_buttons(
            Buttons::NONE,
            t0 + Duration::from_millis(80),
            &cfg,
            combo,
            false,
            &mut sink,
        );
        assert_eq!(
            sink.events,
            vec![
                SinkEvent::Press(Action::MouseBack),
                SinkEvent::Release(Action::MouseBack),
            ]
        );

        sink.events.clear();
        let t1 = t0 + Duration::from_millis(500);
        engine.step_buttons(Buttons::LB, t1, &cfg, combo, false, &mut sink);
        assert!(sink.events.is_empty());
        engine.step_buttons(
            Buttons::LB,
            t1 + COMBO_CHORD_WINDOW + Duration::from_millis(5),
            &cfg,
            combo,
            false,
            &mut sink,
        );
        assert_eq!(sink.events, vec![SinkEvent::Press(Action::MouseBack)]);
        engine.step_buttons(
            Buttons::NONE,
            t1 + COMBO_CHORD_WINDOW + Duration::from_millis(120),
            &cfg,
            combo,
            false,
            &mut sink,
        );
        assert_eq!(
            sink.events,
            vec![
                SinkEvent::Press(Action::MouseBack),
                SinkEvent::Release(Action::MouseBack),
            ]
        );
    }

    #[test]
    fn non_combo_buttons_have_zero_delay_and_dpad_repeats() {
        let mut cfg = Config::default();
        cfg.toggle.combo = vec![ButtonId::Lb, ButtonId::Rb];
        cfg.repeat.initial_delay_ms = 300;
        cfg.repeat.repeat_interval_ms = 60;
        let combo = Buttons::LB.union(Buttons::RB);

        let mut engine = CursorEngine::new();
        let mut sink = MockSink::default();
        let t0 = Instant::now();

        engine.step_buttons(Buttons::SOUTH, t0, &cfg, combo, false, &mut sink);
        assert_eq!(sink.events, vec![SinkEvent::Press(Action::MouseLeft)]);

        sink.events.clear();
        engine.step_buttons(Buttons::DPAD_UP, t0, &cfg, combo, false, &mut sink);
        assert_eq!(
            sink.events,
            vec![
                SinkEvent::Release(Action::MouseLeft),
                SinkEvent::Press(Action::KeyUp),
            ]
        );
        sink.events.clear();
        engine.step_buttons(
            Buttons::DPAD_UP,
            t0 + Duration::from_millis(305),
            &cfg,
            combo,
            false,
            &mut sink,
        );
        assert_eq!(sink.events, vec![SinkEvent::Repeat(Action::KeyUp)]);
    }
}
