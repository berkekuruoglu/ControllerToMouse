use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::state::{Action, ButtonId};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Bg,
    Cs,
    De,
    El,
    Es,
    Fr,
    Hu,
    Lt,
    Nl,
    Pl,
    Pt,
    Sv,
    Tr,
    Uk,
}

impl Language {
    pub const ALL: &[Language] = &[
        Language::En,
        Language::Bg,
        Language::Cs,
        Language::De,
        Language::El,
        Language::Es,
        Language::Fr,
        Language::Hu,
        Language::Lt,
        Language::Nl,
        Language::Pl,
        Language::Pt,
        Language::Sv,
        Language::Tr,
        Language::Uk,
    ];

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Self::En),
            "bg" | "bg-bg" => Some(Self::Bg),
            "cs" | "cs-cz" => Some(Self::Cs),
            "de" | "de-de" | "de-at" | "de-ch" => Some(Self::De),
            "el" | "el-gr" => Some(Self::El),
            "es" | "es-es" | "es-mx" | "es-419" => Some(Self::Es),
            "fr" | "fr-fr" | "fr-ca" => Some(Self::Fr),
            "hu" | "hu-hu" => Some(Self::Hu),
            "lt" | "lt-lt" => Some(Self::Lt),
            "nl" | "nl-nl" | "nl-be" => Some(Self::Nl),
            "pl" | "pl-pl" => Some(Self::Pl),
            "pt" | "pt-pt" | "pt-br" => Some(Self::Pt),
            "sv" | "sv-se" => Some(Self::Sv),
            "tr" | "tr-tr" => Some(Self::Tr),
            "uk" | "uk-ua" => Some(Self::Uk),
            _ => None,
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Bg => "Български",
            Self::Cs => "Čeština",
            Self::De => "Deutsch",
            Self::El => "Ελληνικά",
            Self::Es => "Español",
            Self::Fr => "Français",
            Self::Hu => "Magyar",
            Self::Lt => "Lietuvių",
            Self::Nl => "Nederlands",
            Self::Pl => "Polski",
            Self::Pt => "Português",
            Self::Sv => "Svenska",
            Self::Tr => "Türkçe",
            Self::Uk => "Українська",
        }
    }
}

pub fn format_percent(lang: Language, pct: i32) -> String {
    match lang {
        Language::Tr => format!("%{pct}"),
        _ => format!("{pct}%"),
    }
}

#[derive(Debug, Deserialize)]
pub struct Strings {
    pub status: StatusStrings,
    pub tray: TrayStrings,
    pub chrome: ChromeStrings,
    pub home: HomeStrings,
    pub pages: PageStrings,
    pub cursor_page: CursorPageStrings,
    pub scroll_page: ScrollPageStrings,
    pub bindings_page: BindingsPageStrings,
    pub system_page: SystemPageStrings,
    pub errors: ErrorStrings,
    pub buttons: ButtonStrings,
    pub actions: ActionStrings,
}

#[derive(Debug, Deserialize)]
pub struct StatusStrings {
    pub active_pill: String,
    pub active_pill_plural: String,
    pub active_short: String,
    pub paused: String,
    pub disconnected: String,
    pub disconnected_short: String,
    pub searching: String,
    pub tray_active: String,
    pub tray_paused: String,
    pub tray_disconnected: String,
    pub tooltip_starting: String,
    pub tooltip_active: String,
    pub tooltip_paused: String,
    pub tooltip_disconnected: String,
}

#[derive(Debug, Deserialize)]
pub struct TrayStrings {
    pub open_panel: String,
    pub pause: String,
    pub resume: String,
    pub open_config: String,
    pub reload_config: String,
    pub autostart: String,
    pub quit: String,
}

#[derive(Debug, Deserialize)]
pub struct ChromeStrings {
    pub hide_to_tray: String,
    pub maximize: String,
    pub minimize: String,
    pub back_home: String,
}

#[derive(Debug, Deserialize)]
pub struct HomeStrings {
    pub mode_active: String,
    pub mode_paused: String,
    pub disconnected_notice: String,
    pub metric_cursor: String,
    pub metric_trigger_scale: String,
    pub metric_unit_pps: String,
    pub metric_scroll: String,
    pub metric_unit_tps: String,
    pub scroll_dir_normal: String,
    pub scroll_dir_natural: String,
    pub section_control: String,
    pub row_cursor_title: String,
    pub row_cursor_note: String,
    pub preset_precision: String,
    pub preset_balanced: String,
    pub preset_fast: String,
    pub row_scroll_title: String,
    pub row_scroll_note: String,
    pub row_bindings_title: String,
    pub row_bindings_note_rumble_on: String,
    pub row_bindings_note_rumble_off: String,
    pub row_bindings_note_no_rumble: String,
    pub row_bindings_summary: String,
    pub section_system: String,
    pub row_language_title: String,
    pub row_language_note: String,
    pub row_autostart_title: String,
    pub row_autostart_note_on: String,
    pub row_autostart_note_off: String,
    pub combo_off: String,
}

#[derive(Debug, Deserialize)]
pub struct PageStrings {
    pub cursor: String,
    pub scroll: String,
    pub bindings: String,
    pub system: String,
}

#[derive(Debug, Deserialize)]
pub struct CursorPageStrings {
    pub section_preview: String,
    pub no_controller_note: String,
    pub left_stick_label: String,
    pub left_stick_value: String,
    pub lt_label: String,
    pub rt_label: String,
    pub section_motion: String,
    pub base_speed_title: String,
    pub base_speed_note: String,
    pub deadzone_title: String,
    pub deadzone_note: String,
    pub curve_title: String,
    pub curve_note: String,
    pub lt_title: String,
    pub lt_note: String,
    pub rt_title: String,
    pub rt_note: String,
    pub invert_y_title: String,
    pub invert_y_note: String,
    pub invert_x_title: String,
    pub invert_x_note: String,
    pub reset_button: String,
}

#[derive(Debug, Deserialize)]
pub struct ScrollPageStrings {
    pub section_preview: String,
    pub no_controller_note: String,
    pub right_stick_label: String,
    pub right_stick_value: String,
    pub section_settings: String,
    pub vertical_title: String,
    pub vertical_note: String,
    pub horizontal_title: String,
    pub horizontal_note: String,
    pub deadzone_title: String,
    pub deadzone_note: String,
    pub invert_v_title: String,
    pub invert_v_note: String,
    pub invert_h_title: String,
    pub invert_h_note: String,
    pub reset_button: String,
}

#[derive(Debug, Deserialize)]
pub struct BindingsPageStrings {
    pub section_toggle: String,
    pub combo_title: String,
    pub combo_note: String,
    pub hold_title: String,
    pub hold_note: String,
    pub hold_instant: String,
    pub hold_seconds: String,
    pub osd_title: String,
    pub osd_note: String,
    pub rumble_title: String,
    pub rumble_note: String,
    pub rumble_strength_title: String,
    pub rumble_strength_note: String,
    pub repeat_delay_title: String,
    pub repeat_delay_note: String,
    pub section_mappings: String,
    pub combo_part_note: String,
    pub pressed_badge: String,
    pub reset_button: String,
}

#[derive(Debug, Deserialize)]
pub struct SystemPageStrings {
    pub section_language: String,
    pub language_title: String,
    pub language_note: String,
    pub section_config: String,
    pub location_label: String,
    pub file_actions_title: String,
    pub file_actions_note: String,
    pub open_file_button: String,
    pub reload_button: String,
    pub section_about: String,
    pub version_title: String,
    pub version_note: String,
    pub releases_button: String,
}

#[derive(Debug, Deserialize)]
pub struct ErrorStrings {
    pub config_read_failed: String,
    pub config_empty: String,
    pub config_parse_failed: String,
    pub config_write_failed: String,
    pub config_save_failed: String,
    pub autostart_failed: String,
    pub action_reset_defaults: String,
    pub action_dismiss: String,
}

#[derive(Debug, Deserialize)]
pub struct ButtonStrings {
    pub south: String,
    pub east: String,
    pub west: String,
    pub north: String,
    pub lb: String,
    pub rb: String,
    pub back: String,
    pub start: String,
    pub l3: String,
    pub r3: String,
    pub dpad_up: String,
    pub dpad_down: String,
    pub dpad_left: String,
    pub dpad_right: String,
}

#[derive(Debug, Deserialize)]
pub struct ActionStrings {
    pub none: String,
    pub mouse_left: String,
    pub mouse_right: String,
    pub mouse_middle: String,
    pub mouse_back: String,
    pub mouse_forward: String,
    pub key_enter: String,
    pub key_escape: String,
    pub key_up: String,
    pub key_down: String,
    pub key_left: String,
    pub key_right: String,
    pub key_backspace: String,
    pub key_tab: String,
    pub key_space: String,
    pub volume_up: String,
    pub volume_down: String,
    pub volume_mute: String,
    pub media_play_pause: String,
}

impl Strings {
    pub fn button_label(&self, id: ButtonId) -> &str {
        match id {
            ButtonId::South => &self.buttons.south,
            ButtonId::East => &self.buttons.east,
            ButtonId::West => &self.buttons.west,
            ButtonId::North => &self.buttons.north,
            ButtonId::Lb => &self.buttons.lb,
            ButtonId::Rb => &self.buttons.rb,
            ButtonId::Back => &self.buttons.back,
            ButtonId::Start => &self.buttons.start,
            ButtonId::L3 => &self.buttons.l3,
            ButtonId::R3 => &self.buttons.r3,
            ButtonId::DpadUp => &self.buttons.dpad_up,
            ButtonId::DpadDown => &self.buttons.dpad_down,
            ButtonId::DpadLeft => &self.buttons.dpad_left,
            ButtonId::DpadRight => &self.buttons.dpad_right,
        }
    }

    pub fn action_label(&self, action: Action) -> &str {
        match action {
            Action::None => &self.actions.none,
            Action::MouseLeft => &self.actions.mouse_left,
            Action::MouseRight => &self.actions.mouse_right,
            Action::MouseMiddle => &self.actions.mouse_middle,
            Action::MouseBack => &self.actions.mouse_back,
            Action::MouseForward => &self.actions.mouse_forward,
            Action::KeyEnter => &self.actions.key_enter,
            Action::KeyEscape => &self.actions.key_escape,
            Action::KeyUp => &self.actions.key_up,
            Action::KeyDown => &self.actions.key_down,
            Action::KeyLeft => &self.actions.key_left,
            Action::KeyRight => &self.actions.key_right,
            Action::KeyBackspace => &self.actions.key_backspace,
            Action::KeyTab => &self.actions.key_tab,
            Action::KeySpace => &self.actions.key_space,
            Action::VolumeUp => &self.actions.volume_up,
            Action::VolumeDown => &self.actions.volume_down,
            Action::VolumeMute => &self.actions.volume_mute,
            Action::MediaPlayPause => &self.actions.media_play_pause,
        }
    }
}

pub fn strings(lang: Language) -> &'static Strings {
    match lang {
        Language::En => {
            static EN: OnceLock<Strings> = OnceLock::new();
            EN.get_or_init(|| {
                toml::from_str(include_str!("../locales/en.toml"))
                    .expect("locales/en.toml must be valid")
            })
        }
        Language::Bg => {
            static BG: OnceLock<Strings> = OnceLock::new();
            BG.get_or_init(|| {
                toml::from_str(include_str!("../locales/bg.toml"))
                    .expect("locales/bg.toml must be valid")
            })
        }
        Language::Cs => {
            static CS: OnceLock<Strings> = OnceLock::new();
            CS.get_or_init(|| {
                toml::from_str(include_str!("../locales/cs.toml"))
                    .expect("locales/cs.toml must be valid")
            })
        }
        Language::De => {
            static DE: OnceLock<Strings> = OnceLock::new();
            DE.get_or_init(|| {
                toml::from_str(include_str!("../locales/de.toml"))
                    .expect("locales/de.toml must be valid")
            })
        }
        Language::El => {
            static EL: OnceLock<Strings> = OnceLock::new();
            EL.get_or_init(|| {
                toml::from_str(include_str!("../locales/el.toml"))
                    .expect("locales/el.toml must be valid")
            })
        }
        Language::Es => {
            static ES: OnceLock<Strings> = OnceLock::new();
            ES.get_or_init(|| {
                toml::from_str(include_str!("../locales/es.toml"))
                    .expect("locales/es.toml must be valid")
            })
        }
        Language::Fr => {
            static FR: OnceLock<Strings> = OnceLock::new();
            FR.get_or_init(|| {
                toml::from_str(include_str!("../locales/fr.toml"))
                    .expect("locales/fr.toml must be valid")
            })
        }
        Language::Hu => {
            static HU: OnceLock<Strings> = OnceLock::new();
            HU.get_or_init(|| {
                toml::from_str(include_str!("../locales/hu.toml"))
                    .expect("locales/hu.toml must be valid")
            })
        }
        Language::Lt => {
            static LT: OnceLock<Strings> = OnceLock::new();
            LT.get_or_init(|| {
                toml::from_str(include_str!("../locales/lt.toml"))
                    .expect("locales/lt.toml must be valid")
            })
        }
        Language::Nl => {
            static NL: OnceLock<Strings> = OnceLock::new();
            NL.get_or_init(|| {
                toml::from_str(include_str!("../locales/nl.toml"))
                    .expect("locales/nl.toml must be valid")
            })
        }
        Language::Pl => {
            static PL: OnceLock<Strings> = OnceLock::new();
            PL.get_or_init(|| {
                toml::from_str(include_str!("../locales/pl.toml"))
                    .expect("locales/pl.toml must be valid")
            })
        }
        Language::Pt => {
            static PT: OnceLock<Strings> = OnceLock::new();
            PT.get_or_init(|| {
                toml::from_str(include_str!("../locales/pt.toml"))
                    .expect("locales/pt.toml must be valid")
            })
        }
        Language::Sv => {
            static SV: OnceLock<Strings> = OnceLock::new();
            SV.get_or_init(|| {
                toml::from_str(include_str!("../locales/sv.toml"))
                    .expect("locales/sv.toml must be valid")
            })
        }
        Language::Tr => {
            static TR: OnceLock<Strings> = OnceLock::new();
            TR.get_or_init(|| {
                toml::from_str(include_str!("../locales/tr.toml"))
                    .expect("locales/tr.toml must be valid")
            })
        }
        Language::Uk => {
            static UK: OnceLock<Strings> = OnceLock::new();
            UK.get_or_init(|| {
                toml::from_str(include_str!("../locales/uk.toml"))
                    .expect("locales/uk.toml must be valid")
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_bundled_locales_parse_completely() {
        for &lang in Language::ALL {
            let s = strings(lang);
            assert!(!s.home.mode_active.is_empty());
            assert!(!s.tray.quit.is_empty());
            assert!(s.system_page.version_title.contains("{version}"));
            assert!(!s.system_page.releases_button.is_empty());
            for &(btn, _) in crate::state::Buttons::ALL_NAMED {
                assert!(!s.button_label(btn).is_empty());
            }
            for &act in Action::ALL {
                assert!(!s.action_label(act).is_empty());
            }
        }
    }
}
