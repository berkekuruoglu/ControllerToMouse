use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::i18n::Language;
use crate::state::{Action, ButtonId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigWarning {
    WriteFailed,
    ReadFailed,
    ParseFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub language: Language,
    pub cursor: CursorConfig,
    pub scroll: ScrollConfig,
    pub toggle: ToggleConfig,
    pub repeat: RepeatConfig,
    pub bindings: BindingsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CursorConfig {
    /// Temel maksimum imleç hızı (piksel / saniye).
    pub base_speed_pps: f64,
    /// Dairesel ölü bölge (0.0 - 0.9).
    pub deadzone: f64,
    /// Üstel hassasiyet eğrisi (1.0 = lineer, 2.0 = merkeze yakın ince kontrol).
    pub response_curve: f64,
    /// LT tam basılıyken uygulanacak en düşük hız çarpanı (hassas mod).
    pub precision_min_scale: f64,
    /// RT tam basılıyken uygulanacak en yüksek hız çarpanı (turbo mod).
    pub turbo_max_scale: f64,
    /// Tetiklerin ölçeklemeye başlayacağı eşik (0.0 - 0.5).
    pub trigger_deadzone: f64,
    /// Yatay ekseni ters çevir.
    pub invert_x: bool,
    /// Dikey ekseni ters çevir.
    pub invert_y: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScrollConfig {
    /// Maksimum dikey kaydırma hızı (fare tekerleği çentiği / saniye).
    pub vertical_speed_ticks: f64,
    /// Maksimum yatay kaydırma hızı (fare tekerleği çentiği / saniye).
    pub horizontal_speed_ticks: f64,
    /// Sağ analog dairesel ölü bölge.
    pub deadzone: f64,
    /// Kaydırma eğrisi.
    pub response_curve: f64,
    /// Doğal kaydırma (true ise çubuk yukarı itilince sayfa aşağı kayar).
    pub invert_vertical: bool,
    /// Yatay kaydırma yönünü ters çevir.
    pub invert_horizontal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToggleConfig {
    /// Fare modunu açıp kapatan tuş kombinasyonu (varsayılan: L3 + R3).
    pub combo: Vec<ButtonId>,
    /// Açma/kapama anında kontrolcüde kısa titreşim geri bildirimi ver.
    pub rumble_feedback: bool,
    /// Titreşim şiddeti (0.0 - 1.0).
    pub rumble_strength: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RepeatConfig {
    /// D-Pad veya tekrar destekleyen tuş basılı tutulunca ilk tekrar gecikmesi (ms).
    pub initial_delay_ms: u64,
    /// Sonraki tekrar aralığı (ms).
    pub repeat_interval_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BindingsConfig {
    pub south: Action,
    pub east: Action,
    pub west: Action,
    pub north: Action,
    pub lb: Action,
    pub rb: Action,
    pub back: Action,
    pub start: Action,
    pub l3: Action,
    pub r3: Action,
    pub dpad_up: Action,
    pub dpad_down: Action,
    pub dpad_left: Action,
    pub dpad_right: Action,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            base_speed_pps: 1150.0,
            deadzone: 0.14,
            response_curve: 2.1,
            precision_min_scale: 0.28,
            turbo_max_scale: 2.35,
            trigger_deadzone: 0.08,
            invert_x: false,
            invert_y: false,
        }
    }
}

impl Default for ScrollConfig {
    fn default() -> Self {
        Self {
            vertical_speed_ticks: 16.0,
            horizontal_speed_ticks: 12.0,
            deadzone: 0.18,
            response_curve: 1.8,
            invert_vertical: false,
            invert_horizontal: false,
        }
    }
}

impl Default for ToggleConfig {
    fn default() -> Self {
        Self {
            combo: vec![ButtonId::L3, ButtonId::R3],
            rumble_feedback: true,
            rumble_strength: 0.45,
        }
    }
}

impl Default for RepeatConfig {
    fn default() -> Self {
        Self {
            initial_delay_ms: 340,
            repeat_interval_ms: 65,
        }
    }
}

impl Default for BindingsConfig {
    fn default() -> Self {
        Self {
            south: Action::MouseLeft,
            east: Action::MouseRight,
            west: Action::MouseMiddle,
            north: Action::KeyEnter,
            lb: Action::MouseBack,
            rb: Action::MouseForward,
            back: Action::KeyEscape,
            start: Action::None,
            l3: Action::None,
            r3: Action::None,
            dpad_up: Action::KeyUp,
            dpad_down: Action::KeyDown,
            dpad_left: Action::KeyLeft,
            dpad_right: Action::KeyRight,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::default(),
            cursor: CursorConfig::default(),
            scroll: ScrollConfig::default(),
            toggle: ToggleConfig::default(),
            repeat: RepeatConfig::default(),
            bindings: BindingsConfig::default(),
        }
    }
}

impl BindingsConfig {
    pub fn action_for(&self, id: ButtonId) -> Action {
        match id {
            ButtonId::South => self.south,
            ButtonId::East => self.east,
            ButtonId::West => self.west,
            ButtonId::North => self.north,
            ButtonId::Lb => self.lb,
            ButtonId::Rb => self.rb,
            ButtonId::Back => self.back,
            ButtonId::Start => self.start,
            ButtonId::L3 => self.l3,
            ButtonId::R3 => self.r3,
            ButtonId::DpadUp => self.dpad_up,
            ButtonId::DpadDown => self.dpad_down,
            ButtonId::DpadLeft => self.dpad_left,
            ButtonId::DpadRight => self.dpad_right,
        }
    }
}

impl Config {
    /// Değerleri güvenli aralıklara sabitler (hatalı kullanıcı düzenlemelerini önler).
    pub fn sanitize(mut self) -> Self {
        self.cursor.base_speed_pps = self.cursor.base_speed_pps.clamp(50.0, 6000.0);
        self.cursor.deadzone = self.cursor.deadzone.clamp(0.0, 0.85);
        self.cursor.response_curve = self.cursor.response_curve.clamp(0.5, 5.0);
        self.cursor.precision_min_scale = self.cursor.precision_min_scale.clamp(0.05, 1.0);
        self.cursor.turbo_max_scale = self.cursor.turbo_max_scale.clamp(1.0, 6.0);
        self.cursor.trigger_deadzone = self.cursor.trigger_deadzone.clamp(0.0, 0.6);

        self.scroll.vertical_speed_ticks = self.scroll.vertical_speed_ticks.clamp(1.0, 100.0);
        self.scroll.horizontal_speed_ticks = self.scroll.horizontal_speed_ticks.clamp(1.0, 100.0);
        self.scroll.deadzone = self.scroll.deadzone.clamp(0.0, 0.85);
        self.scroll.response_curve = self.scroll.response_curve.clamp(0.5, 5.0);

        self.toggle.rumble_strength = self.toggle.rumble_strength.clamp(0.0, 1.0);
        self.repeat.initial_delay_ms = self.repeat.initial_delay_ms.clamp(80, 2000);
        self.repeat.repeat_interval_ms = self.repeat.repeat_interval_ms.clamp(16, 1000);
        self
    }
}

/// Yapılandırma dosyası yolunu belirler:
/// 1) `.exe` yanında `config.toml` varsa (portable mod) onu kullanır.
/// 2) Aksi halde `%APPDATA%\ControllerToMouse\config.toml` yolunu kullanır.
pub fn resolve_config_path() -> PathBuf {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            let portable = dir.join("config.toml");
            if portable.exists() {
                return portable;
            }
        }
    }

    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata)
            .join("ControllerToMouse")
            .join("config.toml");
    }

    PathBuf::from("config.toml")
}

/// Loads config.toml or writes a documented default file if missing.
pub fn load_or_create(path: &Path) -> (Config, Option<ConfigWarning>) {
    if !path.exists() {
        let default_cfg = Config::default();
        if save_with_header(path, &default_cfg).is_err() {
            return (default_cfg, Some(ConfigWarning::WriteFailed));
        }
        return (default_cfg, None);
    }

    match fs::read_to_string(path) {
        Ok(text) => match toml::from_str::<Config>(&text) {
            Ok(cfg) => (cfg.sanitize(), None),
            Err(_) => (Config::default(), Some(ConfigWarning::ParseFailed)),
        },
        Err(_) => (Config::default(), Some(ConfigWarning::ReadFailed)),
    }
}

pub fn save_with_header(path: &Path, cfg: &Config) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let body = toml::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let content = format!(
        "# ControllerToMouse configuration file\n\
         # After editing manually, select 'Reload config' from the system tray menu.\n\
         # Languages: en, bg, cs, de, el, es, fr, hu, lt, nl, pl, pt, sv, tr, uk\n\
         # Valid actions: none, mouse_left, mouse_right, mouse_middle, mouse_back, mouse_forward,\n\
         #   key_enter, key_escape, key_up, key_down, key_left, key_right, key_backspace,\n\
         #   key_tab, key_space, volume_up, volume_down, volume_mute, media_play_pause\n\
         # Valid buttons (for toggle combo): south, east, west, north, lb, rb, back, start, l3, r3,\n\
         #   dpad_up, dpad_down, dpad_left, dpad_right\n\n\
         {body}"
    );
    fs::write(path, content)
}
