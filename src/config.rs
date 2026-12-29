use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::i18n::Language;
use crate::state::{Action, ButtonId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigWarning {
    Write,
    Read,
    Parse,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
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
    pub base_speed_pps: f64,
    pub deadzone: f64,
    pub response_curve: f64,
    pub precision_min_scale: f64,
    pub turbo_max_scale: f64,
    pub trigger_deadzone: f64,
    pub invert_x: bool,
    pub invert_y: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScrollConfig {
    pub vertical_speed_ticks: f64,
    pub horizontal_speed_ticks: f64,
    pub deadzone: f64,
    pub response_curve: f64,
    pub invert_vertical: bool,
    pub invert_horizontal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToggleConfig {
    pub combo: Vec<ButtonId>,
    pub hold_ms: u64,
    pub osd_notification: bool,
    pub rumble_feedback: bool,
    pub rumble_strength: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RepeatConfig {
    pub initial_delay_ms: u64,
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
            hold_ms: 0,
            osd_notification: true,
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

        self.toggle.hold_ms = self.toggle.hold_ms.min(3000);
        self.toggle.rumble_strength = self.toggle.rumble_strength.clamp(0.0, 1.0);
        self.repeat.initial_delay_ms = self.repeat.initial_delay_ms.clamp(80, 2000);
        self.repeat.repeat_interval_ms = self.repeat.repeat_interval_ms.clamp(16, 1000);
        self
    }
}

pub fn resolve_config_path() -> PathBuf {
    if let Ok(exe_path) = std::env::current_exe()
        && let Some(dir) = exe_path.parent()
    {
        let portable = dir.join("config.toml");
        if portable.exists() {
            return portable;
        }
    }

    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata)
            .join("ControllerToMouse")
            .join("config.toml");
    }

    PathBuf::from("config.toml")
}

pub fn backup_path_for(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".bak");
    PathBuf::from(os)
}

fn extract_language_hint(raw: &str) -> Option<Language> {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("language") {
            let rest = rest.trim_start();
            if let Some(rhs) = rest.strip_prefix('=') {
                let val = rhs.split('#').next().unwrap_or("").trim();
                let unquoted = val.trim_matches('"').trim_matches('\'');
                if let Some(lang) = Language::from_code(unquoted) {
                    return Some(lang);
                }
            }
        }
    }
    None
}

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn is_blank_bytes(raw: &[u8]) -> bool {
    raw.iter().all(|b| b.is_ascii_whitespace())
}

fn write_backup_if_nonempty(path: &Path, raw: &[u8]) -> std::io::Result<()> {
    if is_blank_bytes(raw) {
        return Ok(());
    }
    let backup = backup_path_for(path);
    if fs::read(&backup).ok().as_deref() == Some(raw) {
        return Ok(());
    }
    fs::write(&backup, raw)
}

fn ensure_backup_before_overwrite(path: &Path) -> std::io::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let raw = fs::read(path)?;
    if raw.is_empty() {
        return Ok(());
    }
    let existing_is_clean = !is_blank_bytes(&raw)
        && std::str::from_utf8(&raw)
            .ok()
            .is_some_and(|text| toml::from_str::<Config>(text).is_ok());
    if existing_is_clean {
        return Ok(());
    }
    write_backup_if_nonempty(path, &raw)
}

fn atomic_write_file(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut tmp_os = path.as_os_str().to_os_string();
    tmp_os.push(format!(".tmp.{}.{seq}", std::process::id()));
    let tmp_path = PathBuf::from(tmp_os);

    let write_res = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(content)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}

pub fn load_or_create(path: &Path) -> (Config, Option<ConfigWarning>) {
    if !path.exists() {
        let default_cfg = Config::default();
        if save_with_header(path, &default_cfg).is_err() {
            return (default_cfg, Some(ConfigWarning::Write));
        }
        return (default_cfg, None);
    }

    let raw = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return (Config::default(), Some(ConfigWarning::Read)),
    };

    if is_blank_bytes(&raw) {
        let _ = write_backup_if_nonempty(path, &raw);
        return (Config::default(), Some(ConfigWarning::Parse));
    }

    match String::from_utf8(raw) {
        Ok(text) => match toml::from_str::<Config>(&text) {
            Ok(cfg) => (cfg.sanitize(), None),
            Err(_) => {
                let _ = write_backup_if_nonempty(path, text.as_bytes());
                let mut fallback = Config::default();
                if let Some(lang) = extract_language_hint(&text) {
                    fallback.language = lang;
                }
                (fallback, Some(ConfigWarning::Parse))
            }
        },
        Err(utf8_err) => {
            let raw_bytes = utf8_err.into_bytes();
            let _ = write_backup_if_nonempty(path, &raw_bytes);
            let lossy = String::from_utf8_lossy(&raw_bytes);
            match toml::from_str::<Config>(&lossy) {
                Ok(cfg) => (cfg.sanitize(), None),
                Err(_) => {
                    let mut fallback = Config::default();
                    if let Some(lang) = extract_language_hint(&lossy) {
                        fallback.language = lang;
                    }
                    (fallback, Some(ConfigWarning::Parse))
                }
            }
        }
    }
}

pub fn save_with_header(path: &Path, cfg: &Config) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    ensure_backup_before_overwrite(path)?;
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
    atomic_write_file(path, content.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "ctm_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn valid_config_round_trips_cleanly() {
        let dir = unique_temp_dir("roundtrip");
        let path = dir.join("config.toml");

        let mut cfg = Config {
            language: Language::Tr,
            ..Default::default()
        };
        cfg.cursor.base_speed_pps = 1425.0;
        cfg.scroll.invert_vertical = true;
        save_with_header(&path, &cfg).expect("save should succeed");

        let (loaded, warn) = load_or_create(&path);
        assert!(warn.is_none());
        assert_eq!(loaded.language, Language::Tr);
        assert_eq!(loaded.cursor.base_speed_pps, 1425.0);
        assert!(loaded.scroll.invert_vertical);
        assert!(!backup_path_for(&path).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_error_backs_up_broken_file_and_preserves_language() {
        let dir = unique_temp_dir("backup");
        let path = dir.join("config.toml");
        let broken = "language = \"tr\"\n\n[cursor]\nbase_speed_pps = 1200oops\n";
        fs::write(&path, broken).expect("write broken config");

        let (fallback, warn) = load_or_create(&path);
        assert_eq!(warn, Some(ConfigWarning::Parse));
        assert_eq!(fallback.language, Language::Tr);

        let bak = backup_path_for(&path);
        assert!(bak.exists(), "backup file must be created on parse error");
        assert_eq!(fs::read_to_string(&bak).unwrap(), broken);

        save_with_header(&path, &fallback).expect("save after parse error");
        assert_eq!(fs::read_to_string(&bak).unwrap(), broken);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_clamps_out_of_range_values() {
        let mut cfg = Config::default();
        cfg.cursor.base_speed_pps = 99_999.0;
        cfg.cursor.deadzone = -0.5;
        cfg.cursor.precision_min_scale = 0.001;
        cfg.scroll.vertical_speed_ticks = 0.0;
        cfg.toggle.rumble_strength = 5.0;
        cfg.repeat.initial_delay_ms = 5;

        let clean = cfg.sanitize();
        assert_eq!(clean.cursor.base_speed_pps, 6000.0);
        assert_eq!(clean.cursor.deadzone, 0.0);
        assert_eq!(clean.cursor.precision_min_scale, 0.05);
        assert_eq!(clean.scroll.vertical_speed_ticks, 1.0);
        assert_eq!(clean.toggle.rumble_strength, 1.0);
        assert_eq!(clean.repeat.initial_delay_ms, 80);
    }

    #[test]
    fn non_utf8_ansi_config_backs_up_raw_bytes_and_preserves_settings() {
        let dir = unique_temp_dir("ansi");
        let path = dir.join("config.toml");

        let mut raw = Vec::new();
        raw.extend_from_slice(b"# T\xfcrk\xe7e a\xe7\xfdklama \xf0\xfe\n");
        raw.extend_from_slice(b"language = \"tr\"\n\n[cursor]\nbase_speed_pps = 1480.0\n");
        fs::write(&path, &raw).expect("write ansi config");

        let (loaded, warn) = load_or_create(&path);
        assert!(warn.is_none());
        assert_eq!(loaded.language, Language::Tr);
        assert_eq!(loaded.cursor.base_speed_pps, 1480.0);

        let bak = backup_path_for(&path);
        assert!(bak.exists());
        assert_eq!(fs::read(&bak).unwrap(), raw);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_refuses_to_overwrite_broken_config_if_backup_fails() {
        let dir = unique_temp_dir("backup_blocked");
        let path = dir.join("config.toml");
        let bak = backup_path_for(&path);
        let broken = "language = \"tr\"\n[cursor]\nbase_speed_pps = invalid_num\n";
        fs::write(&path, broken).expect("write broken config");
        fs::create_dir_all(&bak).expect("block backup path with directory");

        let err = save_with_header(&path, &Config::default());
        assert!(err.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_config_triggers_parse_warning_and_keeps_existing_backup() {
        let dir = unique_temp_dir("empty_config");
        let path = dir.join("config.toml");
        let bak = backup_path_for(&path);
        let prev_bak = "language = \"tr\"\n";
        fs::write(&bak, prev_bak).expect("write previous backup");
        fs::write(&path, "").expect("write empty config");

        let (cfg, warn) = load_or_create(&path);
        assert_eq!(warn, Some(ConfigWarning::Parse));
        assert_eq!(cfg.language, Language::En);
        assert_eq!(fs::read_to_string(&bak).unwrap(), prev_bak);

        fs::write(&path, "   \r\n\t  ").expect("write whitespace config");
        let (_cfg2, warn2) = load_or_create(&path);
        assert_eq!(warn2, Some(ConfigWarning::Parse));
        assert_eq!(fs::read_to_string(&bak).unwrap(), prev_bak);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn atomic_save_overwrites_existing_file_without_leaving_temp_files() {
        let dir = unique_temp_dir("atomic_save");
        let path = dir.join("config.toml");

        let mut cfg = Config {
            language: Language::En,
            ..Default::default()
        };
        cfg.cursor.base_speed_pps = 1100.0;
        save_with_header(&path, &cfg).expect("initial atomic save");

        cfg.language = Language::Tr;
        cfg.cursor.base_speed_pps = 1550.0;
        save_with_header(&path, &cfg).expect("overwrite atomic save");

        let (loaded, warn) = load_or_create(&path);
        assert!(warn.is_none());
        assert_eq!(loaded.language, Language::Tr);
        assert_eq!(loaded.cursor.base_speed_pps, 1550.0);

        let entries: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["config.toml".to_string()]);

        let _ = fs::remove_dir_all(&dir);
    }
}
