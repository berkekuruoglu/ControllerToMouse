use serde::{Deserialize, Serialize};

/// Kontrolcü üzerindeki standartlaştırılmış dijital tuşların bit bayrakları.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Buttons(pub u32);

impl Buttons {
    pub const NONE: Self = Self(0);
    pub const SOUTH: Self = Self(1 << 0); // Xbox A / PS Cross
    pub const EAST: Self = Self(1 << 1); // Xbox B / PS Circle
    pub const WEST: Self = Self(1 << 2); // Xbox X / PS Square
    pub const NORTH: Self = Self(1 << 3); // Xbox Y / PS Triangle
    pub const LB: Self = Self(1 << 4);
    pub const RB: Self = Self(1 << 5);
    pub const BACK: Self = Self(1 << 6); // View / Share / Select
    pub const START: Self = Self(1 << 7); // Menu / Options
    pub const L3: Self = Self(1 << 8); // Sol analog basma
    pub const R3: Self = Self(1 << 9); // Sağ analog basma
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

/// Yapılandırma dosyasında kullanılan tuş kimlikleri.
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

/// Bir kontrolcü tuşuna atanabilecek fare veya klavye eylemleri.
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

    /// Basılı tutulduğunda yazılımsal klavye tekrarı (key-repeat) uygulanacak eylemler.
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

/// Tüm arka uçlardan (XInput + Raw HID) normalize edilmiş tekil kontrolcü anlık görüntüsü.
///
/// Eksen kuralı:
/// - `lx`, `rx`: `-1.0` (sol) .. `+1.0` (sağ)
/// - `ly`, `ry`: `-1.0` (aşağı) .. `+1.0` (yukarı)
/// - `lt`, `rt`: `0.0` (bırakılmış) .. `1.0` (tam basılı)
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

/// Uygulamanın sistem tepsisinde gösterilecek çalışma durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppStatus {
    Active,
    ManuallyPaused,
    NoController,
}

/// Kontrolcünün arayüzde gösterilen anlık canlı değerleri.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LiveTelemetry {
    /// Sol çubuk sapma büyüklüğü (0.0 .. 1.0).
    pub left_mag: f32,
    /// Sağ çubuk sapma büyüklüğü (0.0 .. 1.0).
    pub right_mag: f32,
    /// Sol tetik basma oranı (0.0 .. 1.0).
    pub lt: f32,
    /// Sağ tetik basma oranı (0.0 .. 1.0).
    pub rt: f32,
    /// Anlık hesaplanan imleç hızı (piksel / saniye).
    pub cursor_pps: f32,
    /// Anlık hesaplanan kaydırma hızı (adım / saniye).
    pub scroll_tps: f32,
    /// LT/RT tetiklerinden gelen anlık hız çarpanı.
    pub speed_scale: f32,
    /// Anlık basılı kontrolcü tuşları.
    pub buttons: Buttons,
}

/// Arka plan işçisinin sistem tepsisi ve ayar paneline ilettiği özet bilgi.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusSnapshot {
    pub status: AppStatus,
    pub connected_count: usize,
    pub has_rumble: bool,
    pub telemetry: LiveTelemetry,
}

impl StatusSnapshot {
    /// Sistem tepsisi simgesi ve araç ipucunu etkileyen alanların değişip değişmediğini kontrol eder.
    pub fn tray_eq(&self, other: &Self) -> bool {
        self.status == other.status && self.connected_count == other.connected_count
    }
}

impl Default for StatusSnapshot {
    fn default() -> Self {
        Self {
            status: AppStatus::NoController,
            connected_count: 0,
            has_rumble: false,
            telemetry: LiveTelemetry::default(),
        }
    }
}
