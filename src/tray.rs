use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::i18n::{self, Language};
use crate::state::{AppStatus, StatusSnapshot};

/// System tray menu item identifiers.
pub struct TrayMenuIds {
    pub open_panel: MenuId,
    pub toggle: MenuId,
    pub open_config: MenuId,
    pub reload_config: MenuId,
    pub autostart: MenuId,
    pub quit: MenuId,
}

/// Manages the system tray icon, tooltip, and localized context menu.
pub struct TrayController {
    tray: TrayIcon,
    status_item: MenuItem,
    open_panel_item: MenuItem,
    toggle_item: MenuItem,
    open_config_item: MenuItem,
    reload_config_item: MenuItem,
    autostart_item: CheckMenuItem,
    quit_item: MenuItem,
    icon_active: Icon,
    icon_paused: Icon,
    icon_disconnected: Icon,
    language: Language,
    combo_label: String,
    last_snapshot: Option<StatusSnapshot>,
    pub ids: TrayMenuIds,
}

impl TrayController {
    pub fn new(
        language: Language,
        combo_label: String,
        autostart_enabled: bool,
    ) -> Result<Self, String> {
        let s = i18n::strings(language);
        let icon_active = build_status_icon([91, 214, 162], [7, 38, 26])?;
        let icon_paused = build_status_icon([100, 116, 139], [242, 244, 248])?;
        let icon_disconnected = build_status_icon([255, 122, 110], [255, 255, 255])?;

        let menu = Menu::new();
        let status_item = MenuItem::new(&s.status.searching, false, None);
        let open_panel_item = MenuItem::new(&s.tray.open_panel, true, None);
        let toggle_item = MenuItem::new(
            s.tray.pause.replace("{combo}", &combo_label),
            true,
            None,
        );
        let open_config_item = MenuItem::new(&s.tray.open_config, true, None);
        let reload_config_item = MenuItem::new(&s.tray.reload_config, true, None);
        let autostart_item =
            CheckMenuItem::new(&s.tray.autostart, true, autostart_enabled, None);
        let quit_item = MenuItem::new(&s.tray.quit, true, None);

        let ids = TrayMenuIds {
            open_panel: open_panel_item.id().clone(),
            toggle: toggle_item.id().clone(),
            open_config: open_config_item.id().clone(),
            reload_config: reload_config_item.id().clone(),
            autostart: autostart_item.id().clone(),
            quit: quit_item.id().clone(),
        };

        menu.append(&status_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&open_panel_item).map_err(|e| e.to_string())?;
        menu.append(&toggle_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&open_config_item).map_err(|e| e.to_string())?;
        menu.append(&reload_config_item)
            .map_err(|e| e.to_string())?;
        menu.append(&autostart_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&quit_item).map_err(|e| e.to_string())?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(&s.status.tooltip_starting)
            .with_icon(icon_disconnected.clone())
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            tray,
            status_item,
            open_panel_item,
            toggle_item,
            open_config_item,
            reload_config_item,
            autostart_item,
            quit_item,
            icon_active,
            icon_paused,
            icon_disconnected,
            language,
            combo_label,
            last_snapshot: None,
            ids,
        })
    }

    pub fn update_locale_and_combo(&mut self, language: Language, combo_label: String) {
        if self.language == language && self.combo_label == combo_label {
            return;
        }
        self.language = language;
        self.combo_label = combo_label;
        let s = i18n::strings(language);
        self.open_panel_item.set_text(&s.tray.open_panel);
        self.open_config_item.set_text(&s.tray.open_config);
        self.reload_config_item.set_text(&s.tray.reload_config);
        self.autostart_item.set_text(&s.tray.autostart);
        self.quit_item.set_text(&s.tray.quit);
        self.last_snapshot = None;
    }

    pub fn update_status(&mut self, snap: &StatusSnapshot) {
        if self.last_snapshot.as_ref().is_some_and(|prev| prev.tray_eq(snap)) {
            return;
        }
        self.last_snapshot = Some(snap.clone());

        let s = i18n::strings(self.language);
        let count_str = snap.connected_count.to_string();
        let combo = &self.combo_label;

        let (icon, status_text, tooltip, toggle_text) = match snap.status {
            AppStatus::Active => (
                &self.icon_active,
                s.status.tray_active.replace("{count}", &count_str),
                s.status
                    .tooltip_active
                    .replace("{count}", &count_str)
                    .replace("{combo}", combo),
                s.tray.pause.replace("{combo}", combo),
            ),
            AppStatus::ManuallyPaused => (
                &self.icon_paused,
                s.status.tray_paused.replace("{count}", &count_str),
                s.status.tooltip_paused.replace("{combo}", combo),
                s.tray.resume.replace("{combo}", combo),
            ),
            AppStatus::NoController => (
                &self.icon_disconnected,
                s.status.tray_disconnected.clone(),
                s.status.tooltip_disconnected.clone(),
                s.tray.pause.replace("{combo}", combo),
            ),
        };

        let _ = self.tray.set_icon(Some(icon.clone()));
        let _ = self.tray.set_tooltip(Some(tooltip));
        self.status_item.set_text(status_text);
        self.toggle_item.set_text(toggle_text);
    }

    pub fn autostart_checked(&self) -> bool {
        self.autostart_item.is_checked()
    }

    pub fn set_autostart_checked(&self, checked: bool) {
        self.autostart_item.set_checked(checked);
    }
}

fn build_status_icon(bg: [u8; 3], fg: [u8; 3]) -> Result<Icon, String> {
    let rgba = render_icon_rgba(bg, fg);
    Icon::from_rgba(rgba, 32, 32).map_err(|e| e.to_string())
}

/// Generates a crisp 32x32 RGBA status icon (reused for both tray and window icon).
pub fn render_icon_rgba(bg: [u8; 3], fg: [u8; 3]) -> Vec<u8> {
    const SIZE: usize = 32;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let center = 15.5f32;
    let radius = 14.2f32;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > radius + 0.8 {
                continue;
            }

            let alpha = if dist <= radius - 0.5 {
                255u8
            } else {
                (((radius + 0.8 - dist) / 1.3).clamp(0.0, 1.0) * 255.0) as u8
            };

            let is_border = dist > radius - 1.8;
            let is_cursor = point_in_cursor_arrow(x as f32, y as f32);

            let color = if is_cursor {
                fg
            } else if is_border {
                [
                    (bg[0] as u16 * 3 / 4) as u8,
                    (bg[1] as u16 * 3 / 4) as u8,
                    (bg[2] as u16 * 3 / 4) as u8,
                ]
            } else {
                bg
            };

            let idx = (y * SIZE + x) * 4;
            rgba[idx] = color[0];
            rgba[idx + 1] = color[1];
            rgba[idx + 2] = color[2];
            rgba[idx + 3] = alpha;
        }
    }

    rgba
}

fn point_in_cursor_arrow(x: f32, y: f32) -> bool {
    let in_head = x >= 10.0 && (7.0..=23.0).contains(&y) && (x - 10.0) <= (y - 7.0) * 0.92 && {
        if y > 18.0 {
            x <= 10.0 + (23.0 - y) * 1.15
        } else {
            true
        }
    };

    let dx = x - 15.0;
    let dy = y - 17.5;
    let in_tail = (17.0..=24.5).contains(&y) && (dx - dy * 0.52).abs() <= 1.65;

    in_head || in_tail
}
