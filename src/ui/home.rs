use eframe::egui::{self, Align, Frame, Margin, Stroke, Ui, vec2};

use crate::config::Config;
use crate::i18n::{self, Language, Strings};
use crate::state::{AppStatus, ButtonId, StatusSnapshot};
use crate::ui::theme::{
    self, ACCENT_ACTIVE, COLOR_DANGER, IconKind, ON_ACCENT_ACTIVE, PAGE_MARGIN, TEXT_MUTED,
    TEXT_PRIMARY,
};
use crate::ui::{Page, UiActions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpeedPreset {
    Precision,
    Balanced,
    Fast,
}

fn detect_speed_preset(pps: f64) -> Option<SpeedPreset> {
    if (pps - 750.0).abs() <= 40.0 {
        Some(SpeedPreset::Precision)
    } else if (pps - 1150.0).abs() <= 40.0 {
        Some(SpeedPreset::Balanced)
    } else if (pps - 1650.0).abs() <= 60.0 {
        Some(SpeedPreset::Fast)
    } else {
        None
    }
}

/// Home screen: status-colored top region (mode choice + live horizontal bars),
/// followed by grouped neutral setting rows.
pub fn show_home(
    ui: &mut Ui,
    snap: &StatusSnapshot,
    cfg: &mut Config,
    autostart_on: &mut bool,
    banner_error: &Option<(String, Option<String>)>,
    actions: &mut UiActions,
) {
    let s = i18n::strings(cfg.language);
    let colors = theme::mode_colors(snap.status);
    let connected = snap.status != AppStatus::NoController;

    // -----------------------------------------------------------------------
    // 1. STATUS-COLORED TOP REGION
    // -----------------------------------------------------------------------
    Frame::NONE
        .fill(colors.header_bg)
        .stroke(Stroke::NONE)
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            theme::window_chrome_bar(
                ui,
                &s.chrome,
                |ui| {
                    theme::draw_icon(ui, theme::ICON_ROW, IconKind::Gamepad, colors.accent);
                    ui.add_space(6.0);
                    ui.label(theme::text_title("ControllerToMouse"));
                },
                |ui| {
                    render_status_pill(ui, snap, s);
                },
            );

            theme::centered_content(ui, |ui| {
                ui.add_space(4.0);

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    let is_active = snap.status == AppStatus::Active;
                    let is_paused = snap.status == AppStatus::ManuallyPaused;

                    if theme::primary_mode_choice(
                        ui,
                        &s.home.mode_active,
                        IconKind::Cursor,
                        is_active,
                        &colors,
                        connected,
                    )
                    .clicked()
                        && !is_active
                    {
                        actions.set_paused = Some(false);
                    }

                    if theme::primary_mode_choice(
                        ui,
                        &s.home.mode_paused,
                        IconKind::Power,
                        is_paused,
                        &colors,
                        connected,
                    )
                    .clicked()
                        && !is_paused
                    {
                        actions.set_paused = Some(true);
                    }

                    if !connected {
                        ui.add_space(4.0);
                        ui.label(theme::text_note(&s.home.disconnected_notice));
                    }
                });

                ui.add_space(12.0);

                // Side-by-side live horizontal gauges with deadzone tick line
                let avail_w = ui.available_width();
                let col_gap = 20.0;
                let col_w = ((avail_w - col_gap) * 0.5).max(160.0);

                ui.with_layout(egui::Layout::left_to_right(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = col_gap;

                    // Left column: Cursor speed
                    ui.allocate_ui_with_layout(
                        vec2(col_w, 72.0),
                        egui::Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(col_w);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::text_note(&s.home.metric_cursor));
                                ui.with_layout(
                                    egui::Layout::right_to_left(Align::Center),
                                    |ui| {
                                        let scale_txt = if connected {
                                            s.home.metric_trigger_scale.replace(
                                                "{scale}",
                                                &format!("{:.1}", snap.telemetry.speed_scale),
                                            )
                                        } else {
                                            "–".to_string()
                                        };
                                        ui.label(theme::text_note(scale_txt));
                                    },
                                );
                            });
                            let metric_str = if connected {
                                format!("{}", snap.telemetry.cursor_pps.round() as i32)
                            } else {
                                "–".to_string()
                            };
                            ui.with_layout(egui::Layout::left_to_right(Align::BOTTOM), |ui| {
                                ui.label(theme::text_metric(
                                    metric_str,
                                    if connected { TEXT_PRIMARY } else { TEXT_MUTED },
                                ));
                                if connected {
                                    ui.add_space(2.0);
                                    ui.add(
                                        egui::Label::new(theme::text_note(
                                            &s.home.metric_unit_pps,
                                        ))
                                        .selectable(false),
                                    );
                                }
                            });
                            ui.add_space(6.0);
                            theme::live_threshold_bar(
                                ui,
                                snap.telemetry.left_mag,
                                cfg.cursor.deadzone as f32,
                                connected,
                                colors.accent,
                                colors.track_bg,
                            );
                        },
                    );

                    // Right column: Scrolling
                    ui.allocate_ui_with_layout(
                        vec2(col_w, 72.0),
                        egui::Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(col_w);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::text_note(&s.home.metric_scroll));
                                ui.with_layout(
                                    egui::Layout::right_to_left(Align::Center),
                                    |ui| {
                                        let dir_txt = if connected {
                                            if cfg.scroll.invert_vertical {
                                                s.home.scroll_dir_natural.as_str()
                                            } else {
                                                s.home.scroll_dir_normal.as_str()
                                            }
                                        } else {
                                            "–"
                                        };
                                        ui.label(theme::text_note(dir_txt));
                                    },
                                );
                            });
                            let metric_str = if connected {
                                format!("{}", snap.telemetry.scroll_tps.round() as i32)
                            } else {
                                "–".to_string()
                            };
                            ui.with_layout(egui::Layout::left_to_right(Align::BOTTOM), |ui| {
                                ui.label(theme::text_metric(
                                    metric_str,
                                    if connected { TEXT_PRIMARY } else { TEXT_MUTED },
                                ));
                                if connected {
                                    ui.add_space(2.0);
                                    ui.add(
                                        egui::Label::new(theme::text_note(
                                            &s.home.metric_unit_tps,
                                        ))
                                        .selectable(false),
                                    );
                                }
                            });
                            ui.add_space(6.0);
                            theme::live_threshold_bar(
                                ui,
                                snap.telemetry.right_mag,
                                cfg.scroll.deadzone as f32,
                                connected,
                                colors.accent,
                                colors.track_bg,
                            );
                        },
                    );
                });

                ui.add_space(12.0);
            });

            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().line_segment(
                [rect.left_center(), rect.right_center()],
                Stroke::new(1.0, colors.header_border),
            );
        });

    // -----------------------------------------------------------------------
    // 2. NEUTRAL LOWER REGION
    // -----------------------------------------------------------------------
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

                // Section: Control
                ui.add_space(14.0);
                ui.label(theme::text_section(&s.home.section_control));
                ui.add_space(theme::SECTION_BOTTOM_GAP);
                theme::setting_group(ui, |ui| {
                    // Row 1: Cursor speed
                    let speed_note = s
                        .home
                        .row_cursor_note
                        .replace("{pps}", &(cfg.cursor.base_speed_pps.round() as i32).to_string())
                        .replace(
                            "{dz}",
                            &((cfg.cursor.deadzone * 100.0).round() as i32).to_string(),
                        )
                        .replace("{curve}", &format!("{:.1}", cfg.cursor.response_curve));
                    let preset = detect_speed_preset(cfg.cursor.base_speed_pps);
                    let open_cursor = theme::setting_row(
                        ui,
                        Some(IconKind::Cursor),
                        &s.home.row_cursor_title,
                        &speed_note,
                        true,
                        |ui| {
                            let items = [
                                (SpeedPreset::Fast, s.home.preset_fast.as_str(), 1650.0),
                                (
                                    SpeedPreset::Balanced,
                                    s.home.preset_balanced.as_str(),
                                    1150.0,
                                ),
                                (
                                    SpeedPreset::Precision,
                                    s.home.preset_precision.as_str(),
                                    750.0,
                                ),
                            ];
                            let wide = ui.layout().main_dir() == egui::Direction::RightToLeft;
                            if wide {
                                for (p, lbl, val) in items {
                                    if theme::choice_pill(
                                        ui,
                                        lbl,
                                        preset == Some(p),
                                        ACCENT_ACTIVE,
                                        ON_ACCENT_ACTIVE,
                                    )
                                    .clicked()
                                    {
                                        cfg.cursor.base_speed_pps = val;
                                        actions.commit_config = true;
                                    }
                                }
                            } else {
                                for (p, lbl, val) in items.into_iter().rev() {
                                    if theme::choice_pill(
                                        ui,
                                        lbl,
                                        preset == Some(p),
                                        ACCENT_ACTIVE,
                                        ON_ACCENT_ACTIVE,
                                    )
                                    .clicked()
                                    {
                                        cfg.cursor.base_speed_pps = val;
                                        actions.commit_config = true;
                                    }
                                }
                            }
                        },
                    );
                    if open_cursor {
                        actions.navigate = Some(Page::Cursor);
                    }

                    theme::row_divider(ui);

                    // Row 2: Scrolling
                    let scroll_note = s.home.row_scroll_note.replace(
                        "{tps}",
                        &(cfg.scroll.vertical_speed_ticks.round() as i32).to_string(),
                    );
                    let open_scroll = theme::setting_row(
                        ui,
                        Some(IconKind::Scroll),
                        &s.home.row_scroll_title,
                        &scroll_note,
                        true,
                        |ui| {
                            let wide = ui.layout().main_dir() == egui::Direction::RightToLeft;
                            let items = [
                                (true, s.home.scroll_dir_natural.as_str()),
                                (false, s.home.scroll_dir_normal.as_str()),
                            ];
                            if wide {
                                for (inv, lbl) in items {
                                    if theme::choice_pill(
                                        ui,
                                        lbl,
                                        cfg.scroll.invert_vertical == inv,
                                        ACCENT_ACTIVE,
                                        ON_ACCENT_ACTIVE,
                                    )
                                    .clicked()
                                    {
                                        cfg.scroll.invert_vertical = inv;
                                        actions.commit_config = true;
                                    }
                                }
                            } else {
                                for (inv, lbl) in items.into_iter().rev() {
                                    if theme::choice_pill(
                                        ui,
                                        lbl,
                                        cfg.scroll.invert_vertical == inv,
                                        ACCENT_ACTIVE,
                                        ON_ACCENT_ACTIVE,
                                    )
                                    .clicked()
                                    {
                                        cfg.scroll.invert_vertical = inv;
                                        actions.commit_config = true;
                                    }
                                }
                            }
                        },
                    );
                    if open_scroll {
                        actions.navigate = Some(Page::Scroll);
                    }

                    theme::row_divider(ui);

                    // Row 3: Buttons & toggle shortcut
                    let combo_str = format_combo(&cfg.toggle.combo, &s.home.combo_off);
                    let bindings_note = if snap.has_rumble || !connected {
                        if cfg.toggle.rumble_feedback {
                            s.home
                                .row_bindings_note_rumble_on
                                .replace("{combo}", &combo_str)
                        } else {
                            s.home
                                .row_bindings_note_rumble_off
                                .replace("{combo}", &combo_str)
                        }
                    } else {
                        s.home
                            .row_bindings_note_no_rumble
                            .replace("{combo}", &combo_str)
                    };
                    let open_bindings = theme::setting_row(
                        ui,
                        Some(IconKind::Keyboard),
                        &s.home.row_bindings_title,
                        &bindings_note,
                        true,
                        |ui| {
                            ui.label(theme::text_note(&s.home.row_bindings_summary));
                        },
                    );
                    if open_bindings {
                        actions.navigate = Some(Page::Bindings);
                    }
                });

                // Section: System
                theme::section_heading(ui, &s.home.section_system);
                theme::setting_group(ui, |ui| {
                    // Row 4: Language and config (scales cleanly to any number of languages)
                    let open_system = theme::setting_row(
                        ui,
                        Some(IconKind::Sliders),
                        &s.home.row_language_title,
                        &s.home.row_language_note,
                        true,
                        |ui| {
                            let mut selected = cfg.language;
                            egui::ComboBox::from_id_salt("home_language")
                                .selected_text(selected.native_name())
                                .width(136.0)
                                .show_ui(ui, |ui| {
                                    for &lang in Language::ALL {
                                        if ui
                                            .selectable_value(
                                                &mut selected,
                                                lang,
                                                lang.native_name(),
                                            )
                                            .changed()
                                        {
                                            cfg.language = selected;
                                            actions.commit_config = true;
                                        }
                                    }
                                });
                        },
                    );
                    if open_system {
                        actions.navigate = Some(Page::System);
                    }

                    theme::row_divider(ui);

                    // Row 5: Start with Windows
                    let start_note = if *autostart_on {
                        s.home.row_autostart_note_on.as_str()
                    } else {
                        s.home.row_autostart_note_off.as_str()
                    };
                    theme::setting_row(
                        ui,
                        Some(IconKind::Power),
                        &s.home.row_autostart_title,
                        start_note,
                        false,
                        |ui| {
                            if theme::toggle_switch(
                                ui,
                                autostart_on,
                                &s.home.row_autostart_title,
                                ACCENT_ACTIVE,
                            )
                            .changed()
                            {
                                actions.set_autostart = Some(*autostart_on);
                            }
                        },
                    );
                });

                ui.add_space(PAGE_MARGIN);
            });
        });
}

fn render_status_pill(ui: &mut Ui, snap: &StatusSnapshot, s: &Strings) {
    match snap.status {
        AppStatus::Active => {
            let tpl = if snap.connected_count == 1 {
                &s.status.active_pill
            } else {
                &s.status.active_pill_plural
            };
            let label = tpl.replace("{count}", &snap.connected_count.to_string());
            theme::status_pill(ui, IconKind::CheckDot, ACCENT_ACTIVE, &label);
        }
        AppStatus::ManuallyPaused => {
            theme::status_pill(ui, IconKind::PauseDot, TEXT_MUTED, &s.status.paused);
        }
        AppStatus::NoController => {
            theme::status_pill(
                ui,
                IconKind::AlertDot,
                COLOR_DANGER,
                &s.status.disconnected,
            );
        }
    }
}

pub fn format_combo(combo: &[ButtonId], off_label: &str) -> String {
    if combo.is_empty() {
        return off_label.to_string();
    }
    combo
        .iter()
        .map(|b| b.short_label())
        .collect::<Vec<_>>()
        .join(" + ")
}
