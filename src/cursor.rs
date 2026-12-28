use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::config::{Config, CursorConfig};
use crate::output::OutputInjector;
use crate::state::{Action, Buttons, GamepadState};

/// Bir karede (tick) üretilen ayrık fare hareketi ve kaydırma adımları.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MotionOutput {
    pub dx: i32,
    pub dy: i32,
    pub scroll_v: i32,
    pub scroll_h: i32,
}

/// Dairesel ölü bölge (radial deadzone) ve üstel yanıt eğrisi uygular.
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

/// LT / L2 tetiğinden hassas yavaşlatma çarpanı üretir (1.0 -> `precision_min_scale`).
pub fn compute_precision_scale(lt: f32, cfg: &CursorConfig) -> f64 {
    let dz = cfg.trigger_deadzone;
    let denom = (1.0 - dz).max(0.001);
    let lt_norm = (((lt as f64) - dz) / denom).clamp(0.0, 1.0);
    1.0 - lt_norm * (1.0 - cfg.precision_min_scale)
}

/// LT (hassas yavaşlatma) ve RT (turbo hızlandırma) tetiklerinden kademesiz hız çarpanı üretir.
pub fn compute_speed_scale(lt: f32, rt: f32, cfg: &CursorConfig) -> f64 {
    let dz = cfg.trigger_deadzone;
    let denom = (1.0 - dz).max(0.001);

    let rt_norm = (((rt as f64) - dz) / denom).clamp(0.0, 1.0);

    let precision_factor = compute_precision_scale(lt, cfg);
    let turbo_factor = 1.0 + rt_norm * (cfg.turbo_max_scale - 1.0);

    precision_factor * turbo_factor
}

/// İmleç hareketi, kaydırma küsurat biriktirme ve tuş tekrar durum makinesi.
pub struct CursorEngine {
    cursor_rem_x: f64,
    cursor_rem_y: f64,
    scroll_rem_v: f64,
    scroll_rem_h: f64,
    active_actions: HashSet<Action>,
    repeat_next_at: HashMap<Action, Instant>,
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
        }
    }

    /// Duraklatma veya kontrolcü kopmasında tüm birikmiş küsuratları ve tekrar sayaçlarını sıfırlar.
    pub fn reset(&mut self) {
        self.cursor_rem_x = 0.0;
        self.cursor_rem_y = 0.0;
        self.scroll_rem_v = 0.0;
        self.scroll_rem_h = 0.0;
        self.active_actions.clear();
        self.repeat_next_at.clear();
    }

    /// Sol ve sağ analog çubuklardan delta-time + küsurat biriktirmeli hareket üretir.
    pub fn step_motion(&mut self, state: &GamepadState, dt_secs: f64, cfg: &Config) -> MotionOutput {
        // Uyku/donma sonrası imleç sıçramasını engellemek için dt üst sınırı (50ms).
        let dt = dt_secs.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return MotionOutput::default();
        }

        // 1. Sol analog -> imleç hareketi
        let (mut cx, mut cy) = apply_radial_curve(
            state.lx as f64,
            state.ly as f64,
            cfg.cursor.deadzone,
            cfg.cursor.response_curve,
        );

        // Kontrolcüde +Y yukarıdır; ekranda -Y yukarıdır.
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

        // 2. Sağ analog -> dikey ve yatay kaydırma (scroll)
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

    /// Kontrolcü tuşlarının mevcut durumunu bir önceki kareyle kıyaslar (state diff),
    /// fare/klavye basma-bırakma ve yazılımsal klavye tekrarı (key-repeat) olaylarını gönderir.
    pub fn step_buttons(
        &mut self,
        buttons: Buttons,
        now: Instant,
        cfg: &Config,
        combo_mask: Buttons,
        suppress_combo: bool,
        injector: &mut OutputInjector,
    ) {
        let mut desired = HashSet::new();
        for &(id, flag) in Buttons::ALL_NAMED {
            if !buttons.contains(flag) {
                continue;
            }
            if suppress_combo && combo_mask.contains(flag) {
                continue;
            }
            let action = cfg.bindings.action_for(id);
            if action != Action::None {
                desired.insert(action);
            }
        }

        // Bırakılan eylemler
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

        // Yeni basılan eylemler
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

        // Basılı tutulan tekrarlı tuşlar (D-Pad ok tuşları vb.)
        for (&action, next_at) in &mut self.repeat_next_at {
            if now >= *next_at {
                injector.repeat_key(action);
                *next_at = now + repeat_interval;
            }
        }
    }
}

/// Kayan noktalı hareketi tam sayıya dönüştürür, artan küsuratı bir sonraki kareye aktarır.
#[inline]
fn accumulate_step(delta: f64, remainder: &mut f64) -> i32 {
    let total = delta + *remainder;
    let whole = total.trunc();
    *remainder = total - whole;
    whole as i32
}

/// Açma/kapama tuş kombinasyonunu kenar tetiklemeli (edge-triggered) olarak algılar.
pub struct ComboDetector {
    latched: bool,
}

impl ComboDetector {
    pub fn new() -> Self {
        Self { latched: false }
    }

    /// Kombinasyon yeni basıldıysa `true` döner; tüm kombinasyon tuşları bırakılmadan tekrar tetiklenmez.
    pub fn update(&mut self, buttons: Buttons, combo_mask: Buttons) -> bool {
        if combo_mask.is_empty() {
            self.latched = false;
            return false;
        }

        if buttons.contains(combo_mask) {
            if !self.latched {
                self.latched = true;
                return true;
            }
            return false;
        }

        // Tuşlardan herhangi biri bırakıldığında mandalı aç.
        self.latched = false;
        false
    }

    pub fn is_latched(&self) -> bool {
        self.latched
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
        cfg.cursor.base_speed_pps = 100.0; // 100 px/s -> her 4ms'de 0.4 px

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
        // 10 * 0.4 = 4.0 piksel kayıpsız birikmeli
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
        // Toplam 1.0 saniye (20 adım * 0.05s)
        for _ in 0..20 {
            normal_ticks += normal_engine.step_motion(&normal_state, 0.05, &cfg).scroll_v;
            slow_ticks += slow_engine.step_motion(&slow_state, 0.05, &cfg).scroll_v;
        }
        assert_eq!(normal_ticks, 20);
        assert_eq!(slow_ticks, 5); // 20 * 0.25 = 5
    }

    #[test]
    fn combo_detector_triggers_once_per_press() {
        let mut det = ComboDetector::new();
        let combo = Buttons::L3.union(Buttons::R3);
        assert!(!det.update(Buttons::L3, combo));
        assert!(det.update(combo, combo));
        assert!(!det.update(combo, combo)); // basılıyken tekrar tetiklenmez
        assert!(!det.update(Buttons::L3, combo)); // bırakılınca sıfırlanır
        assert!(det.update(combo, combo)); // tekrar basınca yeniden tetiklenir
    }
}
