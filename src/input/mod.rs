pub mod raw_hid;
pub mod xinput;

use std::time::Instant;

use crate::state::GamepadState;
use raw_hid::RawHidStore;
use xinput::{RumbleScheduler, XInputPoller};

/// XInput (Xbox ve uyumlu kollar) ile Raw Input HID (DualSense, DualShock 4, Switch Pro,
/// genel DirectInput/HID kolları) girişlerini tek bir birleşik akışta toplar.
pub struct InputHub {
    xinput: XInputPoller,
    raw_hid: RawHidStore,
    pub rumble: RumbleScheduler,
}

pub struct PollSummary {
    pub connected_count: usize,
    pub xinput_slots: Vec<u32>,
    pub merged: GamepadState,
}

impl InputHub {
    pub fn new(raw_hid: RawHidStore) -> Self {
        Self {
            xinput: XInputPoller::new(),
            raw_hid,
            rumble: RumbleScheduler::new(),
        }
    }

    pub fn poll(&mut self, now: Instant) -> PollSummary {
        let x_states = self.xinput.poll(now);
        let hid_states = self.raw_hid.snapshot();

        let xinput_slots: Vec<u32> = x_states.iter().map(|(slot, _)| *slot).collect();
        let connected_count = x_states.len() + hid_states.len();

        let mut merged = GamepadState::default();
        let mut best_l_sq = 0.0f32;
        let mut best_r_sq = 0.0f32;

        let all_states = x_states
            .into_iter()
            .map(|(_, s)| s)
            .chain(hid_states.into_iter());

        for s in all_states {
            merged.buttons = merged.buttons.union(s.buttons);
            merged.lt = merged.lt.max(s.lt);
            merged.rt = merged.rt.max(s.rt);

            let l_sq = s.lx * s.lx + s.ly * s.ly;
            if l_sq > best_l_sq {
                best_l_sq = l_sq;
                merged.lx = s.lx;
                merged.ly = s.ly;
            }

            let r_sq = s.rx * s.rx + s.ry * s.ry;
            if r_sq > best_r_sq {
                best_r_sq = r_sq;
                merged.rx = s.rx;
                merged.ry = s.ry;
            }
        }

        // Aktif titreşim zamanlamasını ilerlet.
        self.rumble.tick(now, &xinput_slots);

        PollSummary {
            connected_count,
            xinput_slots,
            merged,
        }
    }

    pub fn active_xinput_slots(&self) -> Vec<u32> {
        self.xinput.active_slots()
    }
}
