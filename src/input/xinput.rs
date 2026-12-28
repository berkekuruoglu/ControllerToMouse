use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::UI::Input::XboxController::{
    XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_B, XINPUT_GAMEPAD_BACK, XINPUT_GAMEPAD_DPAD_DOWN,
    XINPUT_GAMEPAD_DPAD_LEFT, XINPUT_GAMEPAD_DPAD_RIGHT, XINPUT_GAMEPAD_DPAD_UP,
    XINPUT_GAMEPAD_LEFT_SHOULDER, XINPUT_GAMEPAD_LEFT_THUMB, XINPUT_GAMEPAD_RIGHT_SHOULDER,
    XINPUT_GAMEPAD_RIGHT_THUMB, XINPUT_GAMEPAD_START, XINPUT_GAMEPAD_X, XINPUT_GAMEPAD_Y,
    XINPUT_STATE, XINPUT_VIBRATION, XInputGetState, XInputSetState,
};

use crate::state::{Buttons, GamepadState};

const DISCONNECTED_RESCAN_INTERVAL: Duration = Duration::from_millis(500);

/// Windows XInput (slot 0..3) okuyucusu.
/// Bağlı olmayan yuvaları 500ms'de bir tarayarak sürücü yükünü en aza indirir.
pub struct XInputPoller {
    connected: [bool; 4],
    last_scan: [Instant; 4],
}

impl XInputPoller {
    pub fn new() -> Self {
        let past = Instant::now() - DISCONNECTED_RESCAN_INTERVAL;
        Self {
            connected: [false; 4],
            last_scan: [past; 4],
        }
    }

    /// Bağlı tüm XInput kontrolcülerini okur ve `(slot_indeksi, GamepadState)` listesi döner.
    pub fn poll(&mut self, now: Instant) -> Vec<(u32, GamepadState)> {
        let mut results = Vec::new();

        for slot in 0..4u32 {
            let idx = slot as usize;
            if !self.connected[idx] && now.duration_since(self.last_scan[idx]) < DISCONNECTED_RESCAN_INTERVAL
            {
                continue;
            }
            self.last_scan[idx] = now;

            let mut raw: XINPUT_STATE = unsafe { std::mem::zeroed() };
            let status = unsafe { XInputGetState(slot, &mut raw) };
            if status == ERROR_SUCCESS {
                self.connected[idx] = true;
                results.push((slot, normalize_xinput(&raw)));
            } else {
                self.connected[idx] = false;
            }
        }

        results
    }

    /// Şu an bağlı olan XInput slot indekslerini döner.
    pub fn active_slots(&self) -> Vec<u32> {
        self.connected
            .iter()
            .enumerate()
            .filter_map(|(i, &ok)| if ok { Some(i as u32) } else { None })
            .collect()
    }
}

fn normalize_xinput(raw: &XINPUT_STATE) -> GamepadState {
    let g = &raw.Gamepad;
    let mut buttons = Buttons::NONE;
    let w = g.wButtons;

    if (w & XINPUT_GAMEPAD_A as u16) != 0 {
        buttons.insert(Buttons::SOUTH);
    }
    if (w & XINPUT_GAMEPAD_B as u16) != 0 {
        buttons.insert(Buttons::EAST);
    }
    if (w & XINPUT_GAMEPAD_X as u16) != 0 {
        buttons.insert(Buttons::WEST);
    }
    if (w & XINPUT_GAMEPAD_Y as u16) != 0 {
        buttons.insert(Buttons::NORTH);
    }
    if (w & XINPUT_GAMEPAD_LEFT_SHOULDER as u16) != 0 {
        buttons.insert(Buttons::LB);
    }
    if (w & XINPUT_GAMEPAD_RIGHT_SHOULDER as u16) != 0 {
        buttons.insert(Buttons::RB);
    }
    if (w & XINPUT_GAMEPAD_BACK as u16) != 0 {
        buttons.insert(Buttons::BACK);
    }
    if (w & XINPUT_GAMEPAD_START as u16) != 0 {
        buttons.insert(Buttons::START);
    }
    if (w & XINPUT_GAMEPAD_LEFT_THUMB as u16) != 0 {
        buttons.insert(Buttons::L3);
    }
    if (w & XINPUT_GAMEPAD_RIGHT_THUMB as u16) != 0 {
        buttons.insert(Buttons::R3);
    }
    if (w & XINPUT_GAMEPAD_DPAD_UP as u16) != 0 {
        buttons.insert(Buttons::DPAD_UP);
    }
    if (w & XINPUT_GAMEPAD_DPAD_DOWN as u16) != 0 {
        buttons.insert(Buttons::DPAD_DOWN);
    }
    if (w & XINPUT_GAMEPAD_DPAD_LEFT as u16) != 0 {
        buttons.insert(Buttons::DPAD_LEFT);
    }
    if (w & XINPUT_GAMEPAD_DPAD_RIGHT as u16) != 0 {
        buttons.insert(Buttons::DPAD_RIGHT);
    }

    GamepadState {
        lx: normalize_i16(g.sThumbLX),
        ly: normalize_i16(g.sThumbLY),
        rx: normalize_i16(g.sThumbRX),
        ry: normalize_i16(g.sThumbRY),
        lt: (g.bLeftTrigger as f32) / 255.0,
        rt: (g.bRightTrigger as f32) / 255.0,
        buttons,
    }
}

#[inline]
fn normalize_i16(v: i16) -> f32 {
    if v >= 0 {
        (v as f32) / 32767.0
    } else {
        (v as f32) / 32768.0
    }
}

/// Açma (tek kısa darbe) ve kapama (çift kısa darbe) için engellemesiz titreşim zamanlayıcısı.
pub struct RumbleScheduler {
    steps: Vec<(Instant, u16, u16)>,
    current_motor: (u16, u16),
    last_slots: Vec<u32>,
}

impl RumbleScheduler {
    pub fn new() -> Self {
        Self {
            steps: Vec::new(),
            current_motor: (0, 0),
            last_slots: Vec::new(),
        }
    }

    /// Fare modu açılırken tek kısa dokunsal darbe.
    pub fn trigger_enabled(&mut self, now: Instant, strength: f32) {
        let s = (strength.clamp(0.0, 1.0) * 65535.0) as u16;
        let low = (s as f32 * 0.55) as u16;
        self.steps = vec![
            (now + Duration::from_millis(80), low, s),
            (now + Duration::from_millis(81), 0, 0),
        ];
    }

    /// Fare modu kapanırken çift kısa darbe.
    pub fn trigger_disabled(&mut self, now: Instant, strength: f32) {
        let s = (strength.clamp(0.0, 1.0) * 65535.0) as u16;
        let low = (s as f32 * 0.7) as u16;
        self.steps = vec![
            (now + Duration::from_millis(55), low, s),
            (now + Duration::from_millis(120), 0, 0),
            (now + Duration::from_millis(175), low, s),
            (now + Duration::from_millis(176), 0, 0),
        ];
    }

    pub fn is_active(&self) -> bool {
        !self.steps.is_empty() || self.current_motor != (0, 0)
    }

    pub fn tick(&mut self, now: Instant, slots: &[u32]) {
        if !slots.is_empty() {
            self.last_slots = slots.to_vec();
        }
        if self.steps.is_empty() {
            if self.current_motor != (0, 0) {
                self.apply_all(slots, 0, 0);
            }
            return;
        }

        while let Some(&(until, _, _)) = self.steps.first() {
            if now >= until {
                self.steps.remove(0);
            } else {
                break;
            }
        }

        let (left, right) = self
            .steps
            .first()
            .map(|&(_, l, r)| (l, r))
            .unwrap_or((0, 0));

        if (left, right) != self.current_motor {
            self.apply_all(slots, left, right);
        }
    }

    pub fn stop_all(&mut self) {
        self.steps.clear();
        let slots = if self.last_slots.is_empty() {
            vec![0, 1, 2, 3]
        } else {
            self.last_slots.clone()
        };
        self.apply_all(&slots, 0, 0);
    }

    fn apply_all(&mut self, slots: &[u32], left: u16, right: u16) {
        self.current_motor = (left, right);
        let vib = XINPUT_VIBRATION {
            wLeftMotorSpeed: left,
            wRightMotorSpeed: right,
        };
        for &slot in slots {
            unsafe {
                XInputSetState(slot, &vib);
            }
        }
    }
}

impl Drop for RumbleScheduler {
    fn drop(&mut self) {
        if self.current_motor != (0, 0) {
            self.stop_all();
        }
    }
}
