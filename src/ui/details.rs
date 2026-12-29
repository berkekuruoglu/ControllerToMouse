use std::path::Path;

use eframe::egui::{self, Align, Frame, Margin, Stroke, Ui, vec2};

use crate::config::{BindingsConfig, Config, CursorConfig, ScrollConfig};
use crate::i18n::{self, Language, Strings};
use crate::state::{Action, AppStatus, ButtonId, Buttons, StatusSnapshot};
use crate::ui::theme::{
    self, ACCENT_ACTIVE, COLOR_DANGER, IconKind, ON_ACCENT_ACTIVE, PAGE_MARGIN, TEXT_MUTED,
};
use crate::ui::{Page, UiActions};

pub fn show_detail_page(
    ui: &mut Ui,
    page: Page,
    snap: &StatusSnapshot,
    cfg: &mut Config,
    config_path: &Path,
    banner_error: &Option<(String, Option<String>)>,
    actions: &mut UiActions,
) {
    let s = i18n::strings(cfg.language);
    let colors = theme::mode_colors(snap.status);
    let page_title = match page {
        Page::Home => return,
        Page::Cursor => s.pages.cursor.as_str(),
        Page::Scroll => s.pages.scroll.as_str(),
        Page::Bindings => s.pages.bindings.as_str(),
        Page::System => s.pages.system.as_str(),
    };

    Frame::NONE
        .fill(colors.header_bg)
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            if theme::window_chrome_bar(
                ui,
                &s.chrome,
                |ui| {
                    if theme::detail_header_back(ui, page_title, &s.chrome.back_home) {
                        actions.navigate = Some(Page::Home);
                    }
                },
                |ui| match snap.status {
                    AppStatus::Active => {
                        theme::status_pill(
                            ui,
                            IconKind::CheckDot,
                            ACCENT_ACTIVE,
                            &s.status.active_short,
                        );
                    }
                    AppStatus::ManuallyPaused => {
                        theme::status_pill(ui, IconKind::PauseDot, TEXT_MUTED, &s.status.paused);
                    }
                    AppStatus::NoController => {
                        theme::status_pill(
                            ui,
                            IconKind::AlertDot,
                            COLOR_DANGER,
                            &s.status.disconnected_short,
                        );
                    }
                },
            ) {
                actions.hide_to_tray = true;
            }

            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().line_segment(
                [rect.left_center(), rect.right_center()],
                Stroke::new(1.0, colors.header_border),
            );
        });

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            theme::centered_content(ui, |ui| {
                if let Some((msg, action_lbl)) = banner_error {
                    ui.add_space(16.0);
                    if theme::error_banner(ui, msg, action_lbl.as_deref()) {
                        actions.resolve_banner = true;
                    }
                }
                match page {
                    Page::Home => {}
                    Page::Cursor => show_cursor_detail(ui, snap, cfg, s, actions),
                    Page::Scroll => show_scroll_detail(ui, snap, cfg, s, actions),
                    Page::Bindings => show_bindings_detail(ui, snap, cfg, s, actions),
                    Page::System => show_system_detail(ui, cfg, s, config_path, actions),
                }
                ui.add_space(PAGE_MARGIN);
            });
        });
}

fn show_cursor_detail(
    ui: &mut Ui,
    snap: &StatusSnapshot,
    cfg: &mut Config,
    s: &Strings,
    actions: &mut UiActions,
) {
    let connected = snap.status != AppStatus::NoController;

    theme::section_heading(ui, &s.cursor_page.section_preview);
    theme::setting_group(ui, |ui| {
        Frame::NONE
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if !connected {
                    ui.label(theme::text_note(&s.cursor_page.no_controller_note));
                } else {
                    let stick_txt = s
                        .cursor_page
                        .left_stick_value
                        .replace("{pct}", &((snap.telemetry.left_mag * 100.0).round() as i32).to_string())
                        .replace("{pps}", &(snap.telemetry.cursor_pps.round() as i32).to_string());
                    theme::small_meter_row(
                        ui,
                        &s.cursor_page.left_stick_label,
                        &stick_txt,
                        snap.telemetry.left_mag,
                        cfg.cursor.deadzone as f32,
                        ACCENT_ACTIVE,
                    );
                    ui.add_space(12.0);
                    let col_gap = 16.0;
                    let col_w = ((ui.available_width() - col_gap) * 0.5).max(140.0);
                    ui.with_layout(egui::Layout::left_to_right(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.x = col_gap;
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 34.0),
                            egui::Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(col_w);
                                let lt_txt = i18n::format_percent(
                                    cfg.language,
                                    (snap.telemetry.lt * 100.0).round() as i32,
                                );
                                theme::small_meter_row(
                                    ui,
                                    &s.cursor_page.lt_label,
                                    &lt_txt,
                                    snap.telemetry.lt,
                                    cfg.cursor.trigger_deadzone as f32,
                                    ACCENT_ACTIVE,
                                );
                            },
                        );
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 34.0),
                            egui::Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(col_w);
                                let rt_txt = i18n::format_percent(
                                    cfg.language,
                                    (snap.telemetry.rt * 100.0).round() as i32,
                                );
                                theme::small_meter_row(
                                    ui,
                                    &s.cursor_page.rt_label,
                                    &rt_txt,
                                    snap.telemetry.rt,
                                    cfg.cursor.trigger_deadzone as f32,
                                    ACCENT_ACTIVE,
                                );
                            },
                        );
                    });
                }
            });
    });

    theme::section_heading(ui, &s.cursor_page.section_motion);
    theme::setting_group(ui, |ui| {
        let mut preview = false;
        let mut commit = false;

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.base_speed_title,
            &s.cursor_page.base_speed_note,
            false,
            |ui| {
                let lbl = format!(
                    "{} {}",
                    cfg.cursor.base_speed_pps.round() as i32,
                    s.home.metric_unit_pps
                );
                let (ch, cm) = theme::preview_slider(
                    ui,
                    &mut cfg.cursor.base_speed_pps,
                    300.0..=2500.0,
                    25.0,
                    &lbl,
                );
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.deadzone_title,
            &s.cursor_page.deadzone_note,
            false,
            |ui| {
                let mut pct = (cfg.cursor.deadzone * 100.0).round();
                let lbl = i18n::format_percent(cfg.language, pct as i32);
                let (ch, cm) = theme::preview_slider(ui, &mut pct, 0.0..=40.0, 1.0, &lbl);
                if ch || cm {
                    cfg.cursor.deadzone = (pct / 100.0).clamp(0.0, 0.40);
                }
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.curve_title,
            &s.cursor_page.curve_note,
            false,
            |ui| {
                let lbl = format!("{:.1}", cfg.cursor.response_curve);
                let (ch, cm) =
                    theme::preview_slider(ui, &mut cfg.cursor.response_curve, 1.0..=3.5, 0.1, &lbl);
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.lt_title,
            &s.cursor_page.lt_note,
            false,
            |ui| {
                let mut pct = ((cfg.cursor.precision_min_scale * 100.0) / 2.0).round() * 2.0;
                let lbl = i18n::format_percent(cfg.language, pct as i32);
                let (ch, cm) = theme::preview_slider(ui, &mut pct, 10.0..=80.0, 2.0, &lbl);
                if ch || cm {
                    cfg.cursor.precision_min_scale = (pct / 100.0).clamp(0.10, 0.80);
                }
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.rt_title,
            &s.cursor_page.rt_note,
            false,
            |ui| {
                let lbl = format!("{:.2}x", cfg.cursor.turbo_max_scale);
                let (ch, cm) =
                    theme::preview_slider(ui, &mut cfg.cursor.turbo_max_scale, 1.2..=4.0, 0.05, &lbl);
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.invert_y_title,
            &s.cursor_page.invert_y_note,
            false,
            |ui| {
                if theme::toggle_switch(
                    ui,
                    &mut cfg.cursor.invert_y,
                    &s.cursor_page.invert_y_title,
                    ACCENT_ACTIVE,
                )
                .changed()
                {
                    commit = true;
                }
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.cursor_page.invert_x_title,
            &s.cursor_page.invert_x_note,
            false,
            |ui| {
                if theme::toggle_switch(
                    ui,
                    &mut cfg.cursor.invert_x,
                    &s.cursor_page.invert_x_title,
                    ACCENT_ACTIVE,
                )
                .changed()
                {
                    commit = true;
                }
            },
        );

        if preview {
            actions.preview_config = true;
        }
        if commit {
            actions.commit_config = true;
        }
    });

    ui.add_space(16.0);
    if theme::neutral_button(ui, &s.cursor_page.reset_button).clicked() {
        cfg.cursor = CursorConfig::default();
        actions.commit_config = true;
    }
}

fn show_scroll_detail(
    ui: &mut Ui,
    snap: &StatusSnapshot,
    cfg: &mut Config,
    s: &Strings,
    actions: &mut UiActions,
) {
    let connected = snap.status != AppStatus::NoController;

    theme::section_heading(ui, &s.scroll_page.section_preview);
    theme::setting_group(ui, |ui| {
        Frame::NONE
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if !connected {
                    ui.label(theme::text_note(&s.scroll_page.no_controller_note));
                } else {
                    let lbl = s
                        .scroll_page
                        .right_stick_value
                        .replace("{pct}", &((snap.telemetry.right_mag * 100.0).round() as i32).to_string())
                        .replace("{tps}", &(snap.telemetry.scroll_tps.round() as i32).to_string());
                    theme::small_meter_row(
                        ui,
                        &s.scroll_page.right_stick_label,
                        &lbl,
                        snap.telemetry.right_mag,
                        cfg.scroll.deadzone as f32,
                        ACCENT_ACTIVE,
                    );
                }
            });
    });

    theme::section_heading(ui, &s.scroll_page.section_settings);
    theme::setting_group(ui, |ui| {
        let mut preview = false;
        let mut commit = false;

        theme::setting_row(
            ui,
            None,
            &s.scroll_page.vertical_title,
            &s.scroll_page.vertical_note,
            false,
            |ui| {
                let lbl = format!(
                    "{} {}",
                    cfg.scroll.vertical_speed_ticks.round() as i32,
                    s.home.metric_unit_tps
                );
                let (ch, cm) = theme::preview_slider(
                    ui,
                    &mut cfg.scroll.vertical_speed_ticks,
                    2.0..=40.0,
                    1.0,
                    &lbl,
                );
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.scroll_page.horizontal_title,
            &s.scroll_page.horizontal_note,
            false,
            |ui| {
                let lbl = format!(
                    "{} {}",
                    cfg.scroll.horizontal_speed_ticks.round() as i32,
                    s.home.metric_unit_tps
                );
                let (ch, cm) = theme::preview_slider(
                    ui,
                    &mut cfg.scroll.horizontal_speed_ticks,
                    2.0..=30.0,
                    1.0,
                    &lbl,
                );
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.scroll_page.deadzone_title,
            &s.scroll_page.deadzone_note,
            false,
            |ui| {
                let mut pct = (cfg.scroll.deadzone * 100.0).round();
                let lbl = i18n::format_percent(cfg.language, pct as i32);
                let (ch, cm) = theme::preview_slider(ui, &mut pct, 0.0..=45.0, 1.0, &lbl);
                if ch || cm {
                    cfg.scroll.deadzone = (pct / 100.0).clamp(0.0, 0.45);
                }
                preview |= ch;
                commit |= cm;
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.scroll_page.invert_v_title,
            &s.scroll_page.invert_v_note,
            false,
            |ui| {
                if theme::toggle_switch(
                    ui,
                    &mut cfg.scroll.invert_vertical,
                    &s.scroll_page.invert_v_title,
                    ACCENT_ACTIVE,
                )
                .changed()
                {
                    commit = true;
                }
            },
        );
        theme::row_divider(ui);

        theme::setting_row(
            ui,
            None,
            &s.scroll_page.invert_h_title,
            &s.scroll_page.invert_h_note,
            false,
            |ui| {
                if theme::toggle_switch(
                    ui,
                    &mut cfg.scroll.invert_horizontal,
                    &s.scroll_page.invert_h_title,
                    ACCENT_ACTIVE,
                )
                .changed()
                {
                    commit = true;
                }
            },
        );

        if preview {
            actions.preview_config = true;
        }
        if commit {
            actions.commit_config = true;
        }
    });

    ui.add_space(16.0);
    if theme::neutral_button(ui, &s.scroll_page.reset_button).clicked() {
        cfg.scroll = ScrollConfig::default();
        actions.commit_config = true;
    }
}

fn show_bindings_detail(
    ui: &mut Ui,
    snap: &StatusSnapshot,
    cfg: &mut Config,
    s: &Strings,
    actions: &mut UiActions,
) {
    let connected = snap.status != AppStatus::NoController;
    let show_rumble = !connected || snap.has_rumble;

    theme::section_heading(ui, &s.bindings_page.section_toggle);
    theme::setting_group(ui, |ui| {
        let mut preview = false;
        let mut commit = false;

        theme::setting_row(
            ui,
            None,
            &s.bindings_page.combo_title,
            &s.bindings_page.combo_note,
            false,
            |ui| {
                let presets: &[(&str, &[ButtonId])] = &[
                    ("LB + RB", &[ButtonId::Lb, ButtonId::Rb]),
                    ("Start + Back", &[ButtonId::Start, ButtonId::Back]),
                    ("L3 + R3", &[ButtonId::L3, ButtonId::R3]),
                ];
                let wide = ui.layout().main_dir() == egui::Direction::RightToLeft;
                let iter: Vec<_> = if wide {
                    presets.to_vec()
                } else {
                    presets.iter().rev().copied().collect()
                };
                for (lbl, buttons) in iter {
                    let is_sel = cfg.toggle.combo.as_slice() == buttons;
                    if theme::choice_pill(ui, lbl, is_sel, ACCENT_ACTIVE, ON_ACCENT_ACTIVE)
                        .clicked()
                    {
                        cfg.toggle.combo = buttons.to_vec();
                        commit = true;
                    }
                }
            },
        );

        theme::row_divider(ui);
        theme::setting_row(
            ui,
            None,
            &s.bindings_page.hold_title,
            &s.bindings_page.hold_note,
            false,
            |ui| {
                let options: &[(u64, &str)] = &[
                    (1500, "1.5"),
                    (1000, "1"),
                    (500, "0.5"),
                    (0, ""),
                ];
                let wide = ui.layout().main_dir() == egui::Direction::RightToLeft;
                let iter: Vec<_> = if wide {
                    options.to_vec()
                } else {
                    options.iter().rev().copied().collect()
                };
                for (ms, sec) in iter {
                    let lbl = if ms == 0 {
                        s.bindings_page.hold_instant.clone()
                    } else {
                        s.bindings_page.hold_seconds.replace("{sec}", sec)
                    };
                    let is_sel = cfg.toggle.hold_ms == ms;
                    if theme::choice_pill(ui, &lbl, is_sel, ACCENT_ACTIVE, ON_ACCENT_ACTIVE)
                        .clicked()
                    {
                        cfg.toggle.hold_ms = ms;
                        commit = true;
                    }
                }
            },
        );

        theme::row_divider(ui);
        theme::setting_row(
            ui,
            None,
            &s.bindings_page.osd_title,
            &s.bindings_page.osd_note,
            false,
            |ui| {
                if theme::toggle_switch(
                    ui,
                    &mut cfg.toggle.osd_notification,
                    &s.bindings_page.osd_title,
                    ACCENT_ACTIVE,
                )
                .changed()
                {
                    commit = true;
                }
            },
        );

        if show_rumble {
            theme::row_divider(ui);
            theme::setting_row(
                ui,
                None,
                &s.bindings_page.rumble_title,
                &s.bindings_page.rumble_note,
                false,
                |ui| {
                    if theme::toggle_switch(
                        ui,
                        &mut cfg.toggle.rumble_feedback,
                        &s.bindings_page.rumble_title,
                        ACCENT_ACTIVE,
                    )
                    .changed()
                    {
                        commit = true;
                    }
                },
            );

            if cfg.toggle.rumble_feedback {
                theme::row_divider(ui);
                theme::setting_row(
                    ui,
                    None,
                    &s.bindings_page.rumble_strength_title,
                    &s.bindings_page.rumble_strength_note,
                    false,
                    |ui| {
                        let mut pct =
                            (((cfg.toggle.rumble_strength as f64) * 100.0) / 5.0).round() * 5.0;
                        let lbl = i18n::format_percent(cfg.language, pct as i32);
                        let (ch, cm) = theme::preview_slider(ui, &mut pct, 10.0..=100.0, 5.0, &lbl);
                        if ch || cm {
                            cfg.toggle.rumble_strength = (pct / 100.0) as f32;
                        }
                        preview |= ch;
                        commit |= cm;
                    },
                );
            }
        }

        theme::row_divider(ui);
        theme::setting_row(
            ui,
            None,
            &s.bindings_page.repeat_delay_title,
            &s.bindings_page.repeat_delay_note,
            false,
            |ui| {
                let mut ms = cfg.repeat.initial_delay_ms as f64;
                let lbl = format!("{} ms", ms.round() as u64);
                let (ch, cm) = theme::preview_slider(ui, &mut ms, 150.0..=800.0, 10.0, &lbl);
                if ch || cm {
                    cfg.repeat.initial_delay_ms = ms.round() as u64;
                }
                preview |= ch;
                commit |= cm;
            },
        );

        if preview {
            actions.preview_config = true;
        }
        if commit {
            actions.commit_config = true;
        }
    });

    theme::section_heading(ui, &s.bindings_page.section_mappings);
    theme::setting_group(ui, |ui| {
        let mut changed = false;
        let pressed = snap.telemetry.buttons;
        let total = Buttons::ALL_NAMED.len();

        for (idx, &(btn_id, flag)) in Buttons::ALL_NAMED.iter().enumerate() {
            let is_pressed = connected && pressed.contains(flag);
            let current = cfg.bindings.action_for(btn_id);
            let note = if cfg.toggle.combo.contains(&btn_id) {
                s.bindings_page.combo_part_note.as_str()
            } else {
                ""
            };

            theme::setting_row(ui, None, s.button_label(btn_id), note, false, |ui| {
                let mut selected = current;
                egui::ComboBox::from_id_salt(("binding", idx))
                    .selected_text(s.action_label(selected))
                    .width(172.0)
                    .show_ui(ui, |ui| {
                        for &act in Action::ALL {
                            if ui
                                .selectable_value(&mut selected, act, s.action_label(act))
                                .changed()
                            {
                                set_binding(&mut cfg.bindings, btn_id, selected);
                                changed = true;
                            }
                        }
                    });
                if is_pressed {
                    ui.add_space(6.0);
                    theme::status_pill(
                        ui,
                        IconKind::CheckDot,
                        ACCENT_ACTIVE,
                        &s.bindings_page.pressed_badge,
                    );
                }
            });

            if idx + 1 < total {
                theme::row_divider(ui);
            }
        }

        if changed {
            actions.commit_config = true;
        }
    });

    ui.add_space(16.0);
    if theme::neutral_button(ui, &s.bindings_page.reset_button).clicked() {
        cfg.bindings = BindingsConfig::default();
        actions.commit_config = true;
    }
}

fn set_binding(b: &mut BindingsConfig, id: ButtonId, action: Action) {
    match id {
        ButtonId::South => b.south = action,
        ButtonId::East => b.east = action,
        ButtonId::West => b.west = action,
        ButtonId::North => b.north = action,
        ButtonId::Lb => b.lb = action,
        ButtonId::Rb => b.rb = action,
        ButtonId::Back => b.back = action,
        ButtonId::Start => b.start = action,
        ButtonId::L3 => b.l3 = action,
        ButtonId::R3 => b.r3 = action,
        ButtonId::DpadUp => b.dpad_up = action,
        ButtonId::DpadDown => b.dpad_down = action,
        ButtonId::DpadLeft => b.dpad_left = action,
        ButtonId::DpadRight => b.dpad_right = action,
    }
}

fn show_system_detail(
    ui: &mut Ui,
    cfg: &mut Config,
    s: &Strings,
    config_path: &Path,
    actions: &mut UiActions,
) {
    theme::section_heading(ui, &s.system_page.section_language);
    theme::setting_group(ui, |ui| {
        theme::setting_row(
            ui,
            None,
            &s.system_page.language_title,
            &s.system_page.language_note,
            false,
            |ui| {
                let mut selected = cfg.language;
                egui::ComboBox::from_id_salt("system_language")
                    .selected_text(selected.native_name())
                    .width(156.0)
                    .show_ui(ui, |ui| {
                        for &lang in Language::ALL {
                            if ui
                                .selectable_value(&mut selected, lang, lang.native_name())
                                .changed()
                            {
                                cfg.language = selected;
                                actions.commit_config = true;
                            }
                        }
                    });
            },
        );
    });

    theme::section_heading(ui, &s.system_page.section_config);
    theme::setting_group(ui, |ui| {
        let path_str = config_path.display().to_string();
        theme::value_row(ui, &s.system_page.location_label, &path_str);
        theme::row_divider(ui);
        theme::setting_row(
            ui,
            None,
            &s.system_page.file_actions_title,
            &s.system_page.file_actions_note,
            false,
            |ui| {
                let wide = ui.layout().main_dir() == egui::Direction::RightToLeft;
                if wide {
                    if theme::neutral_button(ui, &s.system_page.reload_button).clicked() {
                        actions.reload_config = true;
                    }
                    if theme::neutral_button(ui, &s.system_page.open_file_button).clicked() {
                        actions.open_config_file = true;
                    }
                } else {
                    if theme::neutral_button(ui, &s.system_page.open_file_button).clicked() {
                        actions.open_config_file = true;
                    }
                    if theme::neutral_button(ui, &s.system_page.reload_button).clicked() {
                        actions.reload_config = true;
                    }
                }
            },
        );
    });

    theme::section_heading(ui, &s.system_page.section_about);
    theme::setting_group(ui, |ui| {
        let version_title = s
            .system_page
            .version_title
            .replace("{version}", env!("CARGO_PKG_VERSION"));
        theme::setting_row(
            ui,
            None,
            &version_title,
            &s.system_page.version_note,
            false,
            |ui| {
                if theme::neutral_button(ui, &s.system_page.releases_button).clicked() {
                    actions.open_releases_page = true;
                }
            },
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::LiveTelemetry;

    #[test]
    fn idle_detail_pages_never_trigger_config_saves() {
        let ctx = egui::Context::default();
        theme::configure_context(&ctx);
        let snap = StatusSnapshot {
            status: AppStatus::Active,
            manually_paused: false,
            connected_count: 1,
            has_rumble: true,
            telemetry: LiveTelemetry {
                left_mag: 0.4,
                right_mag: 0.2,
                lt: 0.15,
                rt: 0.45,
                cursor_pps: 350.0,
                scroll_tps: 4.0,
                speed_scale: 1.2,
                buttons: Buttons::NONE,
            },
        };
        let cfg_path = Path::new("config.toml");

        let configs = [
            Config::default(),
            Config {
                language: Language::Tr,
                cursor: CursorConfig {
                    deadzone: 0.145,
                    precision_min_scale: 0.27,
                    response_curve: 2.13,
                    turbo_max_scale: 2.33,
                    ..Default::default()
                },
                scroll: ScrollConfig {
                    deadzone: 0.185,
                    ..Default::default()
                },
                ..Default::default()
            },
        ];

        for base_cfg in configs {
            for page in [Page::Cursor, Page::Scroll, Page::Bindings, Page::System] {
                let mut cfg = base_cfg.clone();
                let mut previews = 0usize;
                let mut commits = 0usize;

                for _ in 0..100 {
                    let mut actions = UiActions::default();
                    let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                        egui::CentralPanel::default().show(ui, |ui| {
                            show_detail_page(
                                ui,
                                page,
                                &snap,
                                &mut cfg,
                                cfg_path,
                                &None,
                                &mut actions,
                            );
                        });
                    });
                    if actions.preview_config {
                        previews += 1;
                    }
                    if actions.commit_config {
                        commits += 1;
                    }
                }

                assert_eq!(previews, 0, "idle page {page:?} emitted preview_config");
                assert_eq!(commits, 0, "idle page {page:?} emitted commit_config");
            }
        }
    }

    #[test]
    fn detail_page_renders_error_banner_without_side_effects() {
        let ctx = egui::Context::default();
        theme::configure_context(&ctx);
        let snap = StatusSnapshot::default();
        let mut cfg = Config::default();
        let banner = Some(("Could not save config.toml".to_string(), Some("Dismiss".to_string())));
        let mut actions = UiActions::default();

        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                show_detail_page(
                    ui,
                    Page::Cursor,
                    &snap,
                    &mut cfg,
                    Path::new("config.toml"),
                    &banner,
                    &mut actions,
                );
            });
        });

        assert!(!actions.preview_config);
        assert!(!actions.commit_config);
        assert!(!actions.resolve_banner);
    }

    #[test]
    fn turkish_percent_formatting_is_consistent() {
        assert_eq!(i18n::format_percent(Language::Tr, 45), "%45");
        assert_eq!(i18n::format_percent(Language::Tr, 0), "%0");
        assert_eq!(i18n::format_percent(Language::En, 45), "45%");
        assert_eq!(i18n::format_percent(Language::De, 14), "14%");
    }
}
