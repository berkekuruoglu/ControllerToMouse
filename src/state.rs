use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Buttons(pub u32);

impl Buttons {
    pub const NONE: Self = Self(0);
    pub const SOUTH: Self = Self(1 << 0);
    pub const EAST: Self = Self(1 << 1);
    pub const WEST: Self = Self(1 << 2);
    pub const NORTH: Self = Self(1 << 3);
    pub const LB: Self = Self(1 << 4);
    pub const RB: Self = Self(1 << 5);
    pub const BACK: Self = Self(1 << 6);
    pub const START: Self = Self(1 << 7);
    pub const L3: Self = Self(1 << 8);
    pub const R3: Self = Self(1 << 9);
    pub const DPAD_UP: Self = Self(1 << 10);
    pub const DPAD_DOWN: Self = Self(1 << 11);
    pub const DPAD_LEFT: Self = Self(1 << 12);
    pub const DPAD_RIGHT: Self = Self(1 << 13);

    pub const ALL_NAMED: &[(ButtonId, Buttons)] = &[
        (ButtonId::South, Self::SOUTH),
        (ButtonId::East, Self::EAST),
        (ButtonId::West, Self::WEST),
        (ButtonId::North, Self::NORTH),
        (ButtonId::Lb, Self::LB),
        (ButtonId::Rb, Self::RB),
        (ButtonId::Back, Self::BACK),
        (ButtonId::Start, Self::START),
        (ButtonId::L3, Self::L3),
        (ButtonId::R3, Self::R3),
        (ButtonId::DpadUp, Self::DPAD_UP),
        (ButtonId::DpadDown, Self::DPAD_DOWN),
        (ButtonId::DpadLeft, Self::DPAD_LEFT),
        (ButtonId::DpadRight, Self::DPAD_RIGHT),
    ];

    #[inline]
    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    #[inline]
    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    #[inline]
    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonId {
    South,
    East,
    West,
    North,
    Lb,
    Rb,
    Back,
    Start,
    L3,
    R3,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
}

impl ButtonId {
    pub fn short_label(self) -> &'static str {
        match self {
            Self::South => "A",
            Self::East => "B",
            Self::West => "X",
            Self::North => "Y",
            Self::Lb => "LB",
            Self::Rb => "RB",
            Self::Back => "Back",
            Self::Start => "Start",
            Self::L3 => "L3",
            Self::R3 => "R3",
            Self::DpadUp => "Up",
            Self::DpadDown => "Down",
            Self::DpadLeft => "Left",
            Self::DpadRight => "Right",
        }
    }

    pub fn to_flag(self) -> Buttons {
        match self {
            Self::South => Buttons::SOUTH,
            Self::East => Buttons::EAST,
            Self::West => Buttons::WEST,
            Self::North => Buttons::NORTH,
            Self::Lb => Buttons::LB,
            Self::Rb => Buttons::RB,
            Self::Back => Buttons::BACK,
            Self::Start => Buttons::START,
            Self::L3 => Buttons::L3,
            Self::R3 => Buttons::R3,
            Self::DpadUp => Buttons::DPAD_UP,
            Self::DpadDown => Buttons::DPAD_DOWN,
            Self::DpadLeft => Buttons::DPAD_LEFT,
            Self::DpadRight => Buttons::DPAD_RIGHT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    None,
    MouseLeft,
    MouseRight,
    MouseMiddle,
    MouseBack,
    MouseForward,
    KeyEnter,
    KeyEscape,
    KeyUp,
    KeyDown,
    KeyLeft,
    KeyRight,
    KeyBackspace,
    KeyTab,
    KeySpace,
    VolumeUp,
    VolumeDown,
    VolumeMute,
    MediaPlayPause,
}

impl Action {
    pub const ALL: &[Action] = &[
        Self::None,
        Self::MouseLeft,
        Self::MouseRight,
        Self::MouseMiddle,
        Self::MouseBack,
        Self::MouseForward,
        Self::KeyEnter,
        Self::KeyEscape,
        Self::KeyUp,
        Self::KeyDown,
        Self::KeyLeft,
        Self::KeyRight,
        Self::KeyBackspace,
        Self::KeyTab,
        Self::KeySpace,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::VolumeMute,
        Self::MediaPlayPause,
    ];

    pub fn supports_repeat(self) -> bool {
        matches!(
            self,
            Self::KeyUp
                | Self::KeyDown
                | Self::KeyLeft
                | Self::KeyRight
                | Self::KeyBackspace
                | Self::VolumeUp
                | Self::VolumeDown
        )
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GamepadState {
    pub lx: f32,
    pub ly: f32,
    pub rx: f32,
    pub ry: f32,
    pub lt: f32,
    pub rt: f32,
    pub buttons: Buttons,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppStatus {
    Active,
    ManuallyPaused,
    NoController,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LiveTelemetry {
    pub left_mag: f32,
    pub right_mag: f32,
    pub lt: f32,
    pub rt: f32,
    pub cursor_pps: f32,
    pub scroll_tps: f32,
    pub speed_scale: f32,
    pub buttons: Buttons,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatusSnapshot {
    pub status: AppStatus,
    pub manually_paused: bool,
    pub connected_count: usize,
    pub has_rumble: bool,
    pub telemetry: LiveTelemetry,
}

impl StatusSnapshot {
    pub fn tray_eq(&self, other: &Self) -> bool {
        self.status == other.status
            && self.manually_paused == other.manually_paused
            && self.connected_count == other.connected_count
    }
}

impl Default for StatusSnapshot {
    fn default() -> Self {
        Self {
            status: AppStatus::NoController,
            manually_paused: false,
            connected_count: 0,
            has_rumble: false,
            telemetry: LiveTelemetry::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_eq_detects_manual_pause_while_disconnected() {
        let a = StatusSnapshot {
            status: AppStatus::NoController,
            manually_paused: false,
            connected_count: 0,
            ..Default::default()
        };
        let b = StatusSnapshot {
            manually_paused: true,
            ..a.clone()
        };
        assert!(!a.tray_eq(&b));
    }
}
