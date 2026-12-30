use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Margin, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::i18n::ChromeStrings;
use crate::state::AppStatus;

pub const WINDOW_DEFAULT: [f32; 2] = [760.0, 640.0];
pub const WINDOW_MIN: [f32; 2] = [600.0, 480.0];
pub const PAGE_MARGIN: f32 = 20.0;
pub const MAX_CONTENT_WIDTH: f32 = 880.0;

pub const ROW_MIN_HEIGHT: f32 = 54.0;
pub const VALUE_ROW_MIN_HEIGHT: f32 = 42.0;
pub const BUTTON_HEIGHT: f32 = 32.0;
pub const PRIMARY_CHOICE_HEIGHT: f32 = 38.0;
pub const BUTTON_PAD_X: f32 = 12.0;
pub const BUTTON_GAP: f32 = 6.0;

pub const RADIUS_GROUP: u8 = 10;
pub const RADIUS_CHOICE: u8 = 8;
pub const RADIUS_BUTTON: u8 = 6;

pub const SECTION_TOP_GAP: f32 = 24.0;
pub const SECTION_BOTTOM_GAP: f32 = 8.0;

pub const ICON_ROW: f32 = 20.0;
pub const ICON_INLINE: f32 = 16.0;
pub const ANIM_SECS: f32 = 0.12;

pub const FONT_NOTE: f32 = 12.0;
pub const FONT_BODY: f32 = 14.0;
pub const FONT_TITLE: f32 = 20.0;
pub const FONT_METRIC: f32 = 40.0;

const SEMIBOLD_FAMILY: &str = "semibold";

pub fn font_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(Arc::from(SEMIBOLD_FAMILY)))
}

pub const BG_BASE: Color32 = Color32::from_rgb(0x0F, 0x11, 0x16);
pub const SURFACE_GROUP: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x27);
pub const SURFACE_ROW_HOVER: Color32 = Color32::from_rgb(0x22, 0x26, 0x30);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x31, 0x35, 0x41);

pub const BTN_BG: Color32 = Color32::from_rgb(0x27, 0x2B, 0x36);
pub const BTN_BG_HOVER: Color32 = Color32::from_rgb(0x30, 0x35, 0x43);
pub const BTN_BG_ACTIVE: Color32 = Color32::from_rgb(0x38, 0x3E, 0x4E);
pub const BTN_BORDER: Color32 = Color32::from_rgb(0x3F, 0x44, 0x53);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF4, 0xF8);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xAE, 0xB5, 0xC4);

pub const ACCENT_ACTIVE: Color32 = Color32::from_rgb(0x5B, 0xD6, 0xA2);
pub const ON_ACCENT_ACTIVE: Color32 = Color32::from_rgb(0x07, 0x26, 0x1A);

pub const ACCENT_NEUTRAL: Color32 = Color32::from_rgb(0x98, 0xA2, 0xB5);
pub const ON_ACCENT_NEUTRAL: Color32 = Color32::from_rgb(0x0F, 0x11, 0x16);

pub const COLOR_DANGER: Color32 = Color32::from_rgb(0xFF, 0x7A, 0x6E);
pub const BANNER_ERROR_BG: Color32 = Color32::from_rgb(0x32, 0x1E, 0x21);
pub const BANNER_ERROR_BORDER: Color32 = Color32::from_rgb(0x6D, 0x34, 0x37);

pub const BAR_TRACK_DARK: Color32 = Color32::from_rgb(0x13, 0x16, 0x1D);
pub const BAR_INACTIVE_FILL: Color32 = Color32::from_rgb(0x47, 0x4F, 0x62);
pub const BAR_THRESHOLD_LINE: Color32 = Color32::from_rgb(0xAE, 0xB5, 0xC4);

pub const fn blend_opaque(base: Color32, tint: Color32, alpha_pct: u16) -> Color32 {
    let inv = 100 - alpha_pct;
    let r = (base.r() as u16 * inv + tint.r() as u16 * alpha_pct) / 100;
    let g = (base.g() as u16 * inv + tint.g() as u16 * alpha_pct) / 100;
    let b = (base.b() as u16 * inv + tint.b() as u16 * alpha_pct) / 100;
    Color32::from_rgb(r as u8, g as u8, b as u8)
}

#[derive(Debug, Clone, Copy)]
pub struct ModeColors {
    pub accent: Color32,
    pub on_accent: Color32,
    pub header_bg: Color32,
    pub header_border: Color32,
    pub header_btn_bg: Color32,
    pub header_btn_hover: Color32,
    pub header_btn_border: Color32,
    pub track_bg: Color32,
}

pub fn mode_colors(status: AppStatus) -> ModeColors {
    match status {
        AppStatus::Active => {
            let header_bg = blend_opaque(BG_BASE, ACCENT_ACTIVE, 20);
            ModeColors {
                accent: ACCENT_ACTIVE,
                on_accent: ON_ACCENT_ACTIVE,
                header_bg,
                header_border: blend_opaque(BORDER_SUBTLE, ACCENT_ACTIVE, 28),
                header_btn_bg: blend_opaque(header_bg, BTN_BG, 55),
                header_btn_hover: blend_opaque(header_bg, BTN_BG_HOVER, 70),
                header_btn_border: blend_opaque(BTN_BORDER, ACCENT_ACTIVE, 22),
                track_bg: blend_opaque(BG_BASE, ACCENT_ACTIVE, 8),
            }
        }
        AppStatus::ManuallyPaused | AppStatus::NoController => {
            let header_bg = Color32::from_rgb(0x17, 0x1A, 0x22);
            ModeColors {
                accent: ACCENT_NEUTRAL,
                on_accent: ON_ACCENT_NEUTRAL,
                header_bg,
                header_border: BORDER_SUBTLE,
                header_btn_bg: BTN_BG,
                header_btn_hover: BTN_BG_HOVER,
                header_btn_border: BTN_BORDER,
                track_bg: BAR_TRACK_DARK,
            }
        }
    }
}

pub fn configure_context(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    let mut fonts = FontDefinitions::default();
    let regular_loaded = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf").ok();
    let semibold_loaded = std::fs::read("C:\\Windows\\Fonts\\seguisb.ttf").ok();

    if let Some(bytes) = regular_loaded {
        fonts
            .font_data
            .insert("segoe_regular".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_regular".to_owned());
    }

    let sb_family = FontFamily::Name(Arc::from(SEMIBOLD_FAMILY));
    if let Some(bytes) = semibold_loaded {
        fonts
            .font_data
            .insert("segoe_semibold".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.insert(
            sb_family,
            vec!["segoe_semibold".to_owned(), "segoe_regular".to_owned()],
        );
    } else {
        let fallback = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        fonts.families.insert(sb_family, fallback);
    }

    ctx.set_fonts(fonts);

    let mut style = (*ctx.global_style()).clone();
    style.animation_time = ANIM_SECS;
    style.spacing.item_spacing = vec2(BUTTON_GAP, 8.0);
    style.spacing.button_padding = vec2(BUTTON_PAD_X, 6.0);
    style.spacing.interact_size.y = BUTTON_HEIGHT;
    style.spacing.combo_width = 176.0;
    style.spacing.slider_width = 180.0;
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG_BASE;
    style.visuals.window_fill = SURFACE_GROUP;
    style.visuals.extreme_bg_color = BAR_TRACK_DARK;
    style.visuals.faint_bg_color = Color32::from_rgb(0x16, 0x19, 0x20);
    style.visuals.override_text_color = Some(TEXT_PRIMARY);
    style.visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    style.visuals.window_corner_radius = CornerRadius::same(RADIUS_GROUP);

    style.visuals.widgets.noninteractive.bg_fill = SURFACE_GROUP;
    style.visuals.widgets.noninteractive.weak_bg_fill = SURFACE_GROUP;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_BUTTON);

    style.visuals.widgets.inactive.bg_fill = BTN_BG;
    style.visuals.widgets.inactive.weak_bg_fill = BTN_BG;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BTN_BORDER);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_BUTTON);

    style.visuals.widgets.hovered.bg_fill = BTN_BG_HOVER;
    style.visuals.widgets.hovered.weak_bg_fill = BTN_BG_HOVER;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_NEUTRAL);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_BUTTON);

    style.visuals.widgets.active.bg_fill = BTN_BG_ACTIVE;
    style.visuals.widgets.active.weak_bg_fill = BTN_BG_ACTIVE;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_BUTTON);

    style.visuals.selection.bg_fill = ACCENT_ACTIVE;
    style.visuals.selection.stroke = Stroke::new(1.0, ON_ACCENT_ACTIVE);

    ctx.set_global_style(style);
}

pub fn text_title(s: impl Into<String>) -> RichText {
    RichText::new(s).font(font_semibold(FONT_TITLE)).color(TEXT_PRIMARY)
}

pub fn text_section(s: impl Into<String>) -> RichText {
    RichText::new(s).font(font_semibold(FONT_BODY)).color(TEXT_PRIMARY)
}

pub fn text_row_title(s: impl Into<String>) -> RichText {
    RichText::new(s).font(font_semibold(FONT_BODY)).color(TEXT_PRIMARY)
}

pub fn text_note(s: impl Into<String>) -> RichText {
    RichText::new(s).font(font_regular(FONT_NOTE)).color(TEXT_MUTED)
}

pub fn text_metric(s: impl Into<String>, color: Color32) -> RichText {
    RichText::new(s).font(font_semibold(FONT_METRIC)).color(color)
}

#[derive(Debug, Clone, Copy)]
pub enum IconKind {
    Gamepad,
    Cursor,
    Scroll,
    Keyboard,
    Sliders,
    Power,
    ChevronRight,
    ArrowLeft,
    Warning,
    AlertDot,
    CheckDot,
    PauseDot,
    Minimize,
    Maximize,
    Close,
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, kind: IconKind, color: Color32) {
    let w = rect.width().min(rect.height());
    let stroke = Stroke::new((w * 0.085).clamp(1.35, 1.85), color);
    let p = |nx: f32, ny: f32| -> Pos2 { pos2(rect.left() + rect.width() * nx, rect.top() + rect.height() * ny) };

    match kind {
        IconKind::Gamepad => {
            let body = Rect::from_min_max(p(0.10, 0.28), p(0.90, 0.78));
            painter.rect_stroke(
                body,
                CornerRadius::same((w * 0.24) as u8),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([p(0.24, 0.53), p(0.40, 0.53)], stroke);
            painter.line_segment([p(0.32, 0.45), p(0.32, 0.61)], stroke);
            painter.circle_filled(p(0.66, 0.47), w * 0.055, color);
            painter.circle_filled(p(0.75, 0.57), w * 0.055, color);
        }
        IconKind::Cursor => {
            let pts = vec![
                p(0.22, 0.14),
                p(0.22, 0.80),
                p(0.41, 0.64),
                p(0.55, 0.88),
                p(0.66, 0.82),
                p(0.52, 0.58),
                p(0.78, 0.56),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
        IconKind::Scroll => {
            let body = Rect::from_min_max(p(0.26, 0.12), p(0.74, 0.88));
            painter.rect_stroke(
                body,
                CornerRadius::same((w * 0.24) as u8),
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([p(0.50, 0.28), p(0.50, 0.44)], stroke);
        }
        IconKind::Keyboard => {
            let body = Rect::from_min_max(p(0.10, 0.24), p(0.90, 0.76));
            painter.rect_stroke(
                body,
                CornerRadius::same((w * 0.14) as u8),
                stroke,
                StrokeKind::Inside,
            );
            for nx in [0.26, 0.42, 0.58, 0.74] {
                painter.circle_filled(p(nx, 0.42), w * 0.045, color);
            }
            painter.line_segment([p(0.30, 0.60), p(0.70, 0.60)], stroke);
        }
        IconKind::Sliders => {
            painter.line_segment([p(0.14, 0.34), p(0.86, 0.34)], stroke);
            painter.line_segment([p(0.14, 0.66), p(0.86, 0.66)], stroke);
            painter.circle_filled(p(0.36, 0.34), w * 0.11, color);
            painter.circle_filled(p(0.66, 0.66), w * 0.11, color);
        }
        IconKind::Power => {
            painter.line_segment([p(0.50, 0.14), p(0.50, 0.46)], stroke);
            let steps = 18;
            let r = w * 0.34;
            let c = rect.center() + vec2(0.0, w * 0.04);
            let start = -std::f32::consts::FRAC_PI_2 + 0.55;
            let end = 3.0 * std::f32::consts::FRAC_PI_2 - 0.55;
            let pts: Vec<Pos2> = (0..=steps)
                .map(|i| {
                    let a = start + (end - start) * (i as f32 / steps as f32);
                    pos2(c.x + a.cos() * r, c.y + a.sin() * r)
                })
                .collect();
            painter.add(Shape::line(pts, stroke));
        }
        IconKind::ChevronRight => {
            painter.add(Shape::line(
                vec![p(0.38, 0.22), p(0.66, 0.50), p(0.38, 0.78)],
                stroke,
            ));
        }
        IconKind::ArrowLeft => {
            painter.line_segment([p(0.78, 0.50), p(0.24, 0.50)], stroke);
            painter.add(Shape::line(
                vec![p(0.48, 0.26), p(0.24, 0.50), p(0.48, 0.74)],
                stroke,
            ));
        }
        IconKind::Warning => {
            painter.add(Shape::closed_line(
                vec![p(0.50, 0.14), p(0.88, 0.84), p(0.12, 0.84)],
                stroke,
            ));
            painter.line_segment([p(0.50, 0.40), p(0.50, 0.60)], stroke);
            painter.circle_filled(p(0.50, 0.72), w * 0.05, color);
        }
        IconKind::AlertDot | IconKind::CheckDot | IconKind::PauseDot => {
            painter.circle_filled(rect.center(), w * 0.26, color);
        }
        IconKind::Minimize => {
            painter.line_segment([p(0.22, 0.54), p(0.78, 0.54)], stroke);
        }
        IconKind::Maximize => {
            let box_r = Rect::from_min_max(p(0.24, 0.24), p(0.76, 0.76));
            painter.rect_stroke(box_r, CornerRadius::same(2), stroke, StrokeKind::Inside);
        }
        IconKind::Close => {
            painter.line_segment([p(0.24, 0.24), p(0.76, 0.76)], stroke);
            painter.line_segment([p(0.76, 0.24), p(0.24, 0.76)], stroke);
        }
    }
}

pub fn draw_icon(ui: &mut Ui, size: f32, kind: IconKind, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_icon(ui.painter(), rect, kind, color);
}

pub fn centered_content(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let avail = ui.available_width();
    let target = (avail - PAGE_MARGIN * 2.0).clamp(240.0, MAX_CONTENT_WIDTH);
    let side = ((avail - target) * 0.5).max(PAGE_MARGIN);
    let prev_gap_x = ui.spacing().item_spacing.x;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(side);
        ui.allocate_ui_with_layout(
            vec2(target, 0.0),
            egui::Layout::top_down(Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = prev_gap_x;
                ui.set_width(target);
                add_contents(ui);
            },
        );
        ui.add_space(side);
    });
}

pub fn section_heading(ui: &mut Ui, title: &str) {
    ui.add_space(SECTION_TOP_GAP);
    ui.label(text_section(title));
    ui.add_space(SECTION_BOTTOM_GAP);
}

pub fn setting_group(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::NONE
        .fill(SURFACE_GROUP)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(RADIUS_GROUP))
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

pub fn row_divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(rect.left() + 14.0, rect.center().y),
            pos2(rect.right() - 14.0, rect.center().y),
        ],
        Stroke::new(1.0, BORDER_SUBTLE),
    );
}

pub fn setting_row(
    ui: &mut Ui,
    icon: Option<IconKind>,
    title: &str,
    note: &str,
    clickable_detail: bool,
    right_controls: impl FnOnce(&mut Ui),
) -> bool {
    let narrow = ui.available_width() < 590.0;
    let mut open_detail = false;

    Frame::NONE
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_min_height(ROW_MIN_HEIGHT - 16.0);
            ui.set_width(ui.available_width());

            if narrow {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        if let Some(kind) = icon {
                            draw_icon(ui, ICON_ROW, kind, TEXT_MUTED);
                            ui.add_space(6.0);
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(text_row_title(title));
                            if !note.is_empty() {
                                ui.label(text_note(note));
                            }
                        });
                        if clickable_detail {
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if detail_arrow_button(ui, title).clicked() {
                                    open_detail = true;
                                }
                            });
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        right_controls(ui);
                    });
                });
            } else {
                ui.horizontal(|ui| {
                    if let Some(kind) = icon {
                        draw_icon(ui, ICON_ROW, kind, TEXT_MUTED);
                        ui.add_space(6.0);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(text_row_title(title));
                        if !note.is_empty() {
                            ui.label(text_note(note));
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if clickable_detail {
                            if detail_arrow_button(ui, title).clicked() {
                                open_detail = true;
                            }
                            ui.add_space(2.0);
                        }
                        right_controls(ui);
                    });
                });
            }
        });

    open_detail
}

pub fn value_row(ui: &mut Ui, label: &str, value: &str) {
    Frame::NONE
        .inner_margin(Margin::symmetric(14, 9))
        .show(ui, |ui| {
            ui.set_min_height(VALUE_ROW_MIN_HEIGHT - 18.0);
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(text_row_title(label));
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(text_note(value));
                });
            });
        });
}

pub fn detail_arrow_button(ui: &mut Ui, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(BUTTON_HEIGHT, BUTTON_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));

    let bg = if resp.is_pointer_button_down_on() {
        BTN_BG_ACTIVE
    } else if resp.hovered() {
        SURFACE_ROW_HOVER
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(RADIUS_BUTTON), bg);
    }
    if resp.has_focus() {
        draw_focus_ring(ui.painter(), rect, CornerRadius::same(RADIUS_BUTTON));
    }

    let icon_rect = Rect::from_center_size(rect.center(), vec2(ICON_INLINE, ICON_INLINE));
    paint_icon(
        ui.painter(),
        icon_rect,
        IconKind::ChevronRight,
        if resp.hovered() { TEXT_PRIMARY } else { TEXT_MUTED },
    );
    resp
}

fn neutral_button_width(ui: &Ui, label: &str) -> f32 {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font_regular(FONT_BODY), TEXT_PRIMARY);
    (galley.size().x + BUTTON_PAD_X * 2.0).max(64.0)
}

pub fn neutral_button(ui: &mut Ui, label: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font_regular(FONT_BODY), TEXT_PRIMARY);
    let width = (galley.size().x + BUTTON_PAD_X * 2.0).max(64.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));

    let bg = if resp.is_pointer_button_down_on() {
        BTN_BG_ACTIVE
    } else if resp.hovered() {
        BTN_BG_HOVER
    } else {
        BTN_BG
    };
    let border = if resp.hovered() { ACCENT_NEUTRAL } else { BTN_BORDER };

    ui.painter().rect(
        rect,
        CornerRadius::same(RADIUS_BUTTON),
        bg,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        draw_focus_ring(ui.painter(), rect, CornerRadius::same(RADIUS_BUTTON));
    }

    ui.painter().galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        TEXT_PRIMARY,
    );
    resp
}

pub fn choice_pill(
    ui: &mut Ui,
    label: &str,
    selected: bool,
    accent: Color32,
    on_accent: Color32,
) -> Response {
    let fg = if selected { on_accent } else { TEXT_PRIMARY };
    let font = if selected {
        font_semibold(FONT_BODY)
    } else {
        font_regular(FONT_BODY)
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let width = (galley.size().x + BUTTON_PAD_X * 2.0).max(58.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, ui.is_enabled(), selected, label));

    let (bg, border) = if selected {
        (accent, accent)
    } else if resp.is_pointer_button_down_on() {
        (BTN_BG_ACTIVE, BTN_BORDER)
    } else if resp.hovered() {
        (BTN_BG_HOVER, ACCENT_NEUTRAL)
    } else {
        (BTN_BG, BTN_BORDER)
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(RADIUS_BUTTON),
        bg,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        draw_focus_ring(ui.painter(), rect, CornerRadius::same(RADIUS_BUTTON));
    }

    ui.painter().galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );
    resp
}

pub fn primary_mode_choice(
    ui: &mut Ui,
    label: &str,
    icon: IconKind,
    selected: bool,
    colors: &ModeColors,
    enabled: bool,
) -> Response {
    let fg = if !enabled {
        TEXT_MUTED
    } else if selected {
        colors.on_accent
    } else {
        TEXT_PRIMARY
    };
    let font = if selected {
        font_semibold(FONT_BODY)
    } else {
        font_regular(FONT_BODY)
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let width = (galley.size().x + ICON_ROW + 8.0 + BUTTON_PAD_X * 2.0).max(126.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, PRIMARY_CHOICE_HEIGHT), sense);
    resp.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, label));

    let (bg, border) = if !enabled {
        (colors.header_btn_bg, colors.header_btn_border)
    } else if selected {
        (colors.accent, colors.accent)
    } else if resp.hovered() {
        (colors.header_btn_hover, ACCENT_NEUTRAL)
    } else {
        (colors.header_btn_bg, colors.header_btn_border)
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(RADIUS_CHOICE),
        bg,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        draw_focus_ring(ui.painter(), rect, CornerRadius::same(RADIUS_CHOICE));
    }

    let content_w = ICON_ROW + 8.0 + galley.size().x;
    let start_x = rect.center().x - content_w * 0.5;
    let icon_rect = Rect::from_center_size(
        pos2(start_x + ICON_ROW * 0.5, rect.center().y),
        vec2(ICON_ROW, ICON_ROW),
    );
    paint_icon(ui.painter(), icon_rect, icon, fg);
    ui.painter().galley(
        pos2(start_x + ICON_ROW + 8.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp
}

pub fn toggle_switch(ui: &mut Ui, on: &mut bool, label: &str, accent: Color32) -> Response {
    let desired = vec2(44.0, 24.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *on, label));

    let how_on = ui.ctx().animate_bool_with_time(resp.id, *on, ANIM_SECS);
    let bg = if *on {
        accent
    } else if resp.hovered() {
        BTN_BG_HOVER
    } else {
        BTN_BG
    };
    let border = if *on { accent } else { BTN_BORDER };
    let radius = CornerRadius::same(12);

    ui.painter()
        .rect(rect, radius, bg, Stroke::new(1.0, border), StrokeKind::Inside);
    if resp.has_focus() {
        draw_focus_ring(ui.painter(), rect, radius);
    }

    let knob_x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), how_on);
    let knob_color = if *on { ON_ACCENT_ACTIVE } else { TEXT_PRIMARY };
    ui.painter()
        .circle_filled(pos2(knob_x, rect.center().y), 8.5, knob_color);
    resp
}

pub fn live_threshold_bar(
    ui: &mut Ui,
    fraction: f32,
    deadzone: f32,
    connected: bool,
    accent: Color32,
    track_bg: Color32,
) {
    let width = ui.available_width().max(80.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.0), Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(5), track_bg);

    let frac = if connected { fraction.clamp(0.0, 1.0) } else { 0.0 };
    let dz = deadzone.clamp(0.0, 0.9);
    let crossed = connected && frac > dz && dz < 0.99;

    if frac > 0.005 {
        let fill_w = (rect.width() * frac).max(6.0).min(rect.width());
        let fill_rect = Rect::from_min_size(rect.min, vec2(fill_w, rect.height()));
        let fill_color = if crossed { accent } else { BAR_INACTIVE_FILL };
        painter.rect_filled(fill_rect, CornerRadius::same(5), fill_color);
    }

    if dz > 0.01 {
        let x = rect.left() + rect.width() * dz;
        let line_color = if crossed { TEXT_PRIMARY } else { BAR_THRESHOLD_LINE };
        painter.line_segment(
            [pos2(x, rect.top() - 2.0), pos2(x, rect.bottom() + 2.0)],
            Stroke::new(1.5, line_color),
        );
    }
}

pub fn error_banner(
    ui: &mut Ui,
    message: &str,
    action_label: Option<&str>,
) -> bool {
    let mut action_clicked = false;
    Frame::NONE
        .fill(BANNER_ERROR_BG)
        .stroke(Stroke::new(1.0, BANNER_ERROR_BORDER))
        .corner_radius(CornerRadius::same(RADIUS_CHOICE))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            let total_w = ui.available_width();
            ui.set_width(total_w);
            let icon_gap = 8.0;
            let btn_gap = 12.0;
            let icon_slot = ICON_INLINE + icon_gap;
            let btn_w = action_label.map_or(0.0, |label| neutral_button_width(ui, label));
            let text_w = if btn_w > 0.0 {
                (total_w - icon_slot - btn_gap - btn_w).max(80.0)
            } else {
                (total_w - icon_slot).max(80.0)
            };

            let text_galley = ui.painter().layout(
                message.to_owned(),
                font_regular(FONT_NOTE),
                TEXT_PRIMARY,
                text_w,
            );
            let min_h = if btn_w > 0.0 {
                BUTTON_HEIGHT
            } else {
                ICON_INLINE
            };
            let row_h = text_galley.size().y.max(min_h);

            ui.allocate_ui_with_layout(
                vec2(total_w, row_h),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    draw_icon(ui, ICON_INLINE, IconKind::Warning, COLOR_DANGER);
                    ui.add_space(icon_gap);
                    ui.allocate_ui_with_layout(
                        vec2(text_w, row_h),
                        egui::Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.set_width(text_w);
                            ui.set_max_width(text_w);
                            let pad_y = ((row_h - text_galley.size().y) * 0.5).max(0.0);
                            if pad_y > 0.0 {
                                ui.add_space(pad_y);
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(message)
                                        .font(font_regular(FONT_NOTE))
                                        .color(TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                        },
                    );
                    if let Some(btn_label) = action_label {
                        ui.add_space(btn_gap);
                        if neutral_button(ui, btn_label).clicked() {
                            action_clicked = true;
                        }
                    }
                },
            );
        });
    action_clicked
}

pub fn window_chrome_bar(
    ui: &mut Ui,
    chrome: &ChromeStrings,
    left_contents: impl FnOnce(&mut Ui),
    status_badge: impl FnOnce(&mut Ui),
) -> bool {
    let mut close_clicked = false;
    let bar_h = 40.0;
    let (bar_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), bar_h), Sense::hover());

    let controls_w = 122.0;
    let drag_rect = Rect::from_min_max(
        bar_rect.min,
        pos2((bar_rect.right() - controls_w).max(bar_rect.left()), bar_rect.bottom()),
    );
    let drag_resp = ui.interact(drag_rect, ui.id().with("titlebar_drag"), Sense::click_and_drag());
    if drag_resp.double_clicked() {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
    } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_space(PAGE_MARGIN);
            left_contents(ui);

            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                if chrome_button(ui, IconKind::Close, &chrome.hide_to_tray, true).clicked() {
                    close_clicked = true;
                }
                let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                if chrome_button(ui, IconKind::Maximize, &chrome.maximize, false).clicked() {
                    ui.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                }
                if chrome_button(ui, IconKind::Minimize, &chrome.minimize, false).clicked() {
                    ui.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                ui.add_space(10.0);
                status_badge(ui);
            });
        });
    });

    close_clicked
}

fn chrome_button(ui: &mut Ui, kind: IconKind, label: &str, is_close: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 28.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));

    if resp.hovered() {
        let bg = if is_close {
            Color32::from_rgb(0x9E, 0x2A, 0x2B)
        } else {
            BTN_BG_HOVER
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(RADIUS_BUTTON), bg);
    }
    if resp.has_focus() {
        draw_focus_ring(ui.painter(), rect, CornerRadius::same(RADIUS_BUTTON));
    }

    let icon_rect = Rect::from_center_size(rect.center(), vec2(14.0, 14.0));
    paint_icon(
        ui.painter(),
        icon_rect,
        kind,
        if resp.hovered() { TEXT_PRIMARY } else { TEXT_MUTED },
    );
    resp
}

pub fn handle_window_resize_borders(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let rect = ctx.content_rect();
    let edge = 6.0;
    let pointer = ctx.input(|i| i.pointer.hover_pos());
    let Some(pos) = pointer else {
        return;
    };

    let left = pos.x - rect.left() <= edge;
    let right = rect.right() - pos.x <= edge;
    let top = pos.y - rect.top() <= edge;
    let bottom = rect.bottom() - pos.y <= edge;

    use egui::{CursorIcon, ResizeDirection};
    let dir = match (left, right, top, bottom) {
        (true, _, true, _) => Some((ResizeDirection::NorthWest, CursorIcon::ResizeNwSe)),
        (_, true, true, _) => Some((ResizeDirection::NorthEast, CursorIcon::ResizeNeSw)),
        (true, _, _, true) => Some((ResizeDirection::SouthWest, CursorIcon::ResizeNeSw)),
        (_, true, _, true) => Some((ResizeDirection::SouthEast, CursorIcon::ResizeNwSe)),
        (true, _, _, _) => Some((ResizeDirection::West, CursorIcon::ResizeHorizontal)),
        (_, true, _, _) => Some((ResizeDirection::East, CursorIcon::ResizeHorizontal)),
        (_, _, true, _) => Some((ResizeDirection::North, CursorIcon::ResizeVertical)),
        (_, _, _, true) => Some((ResizeDirection::South, CursorIcon::ResizeVertical)),
        _ => None,
    };

    if let Some((resize_dir, cursor)) = dir {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(resize_dir));
        }
    }
}

pub fn apply_windows11_dwm_chrome(hwnd: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND, DwmSetWindowAttribute,
    };

    if hwnd == 0 {
        return;
    }
    unsafe {
        let dark: u32 = 1;
        DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        let round: u32 = DWMWCP_ROUND as u32;
        DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &round as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        let border_color: u32 = 0x0041_3531;
        DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_BORDER_COLOR as u32,
            &border_color as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn draw_focus_ring(painter: &egui::Painter, rect: Rect, radius: CornerRadius) {
    painter.rect_stroke(
        rect.expand(1.5),
        radius,
        Stroke::new(2.0, ACCENT_ACTIVE),
        StrokeKind::Outside,
    );
}

pub fn status_pill(ui: &mut Ui, icon: IconKind, icon_color: Color32, text: &str) {
    ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        draw_icon(ui, ICON_INLINE, icon, icon_color);
        ui.label(RichText::new(text).font(font_semibold(FONT_NOTE)).color(TEXT_PRIMARY));
    });
}

pub fn detail_header_back(ui: &mut Ui, title: &str, back_label: &str) -> bool {
    let mut go_back = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(BUTTON_HEIGHT, BUTTON_HEIGHT), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, back_label));
        let bg = if resp.is_pointer_button_down_on() {
            BTN_BG_ACTIVE
        } else if resp.hovered() {
            BTN_BG_HOVER
        } else {
            BTN_BG
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(RADIUS_BUTTON),
            bg,
            Stroke::new(1.0, BTN_BORDER),
            StrokeKind::Inside,
        );
        if resp.has_focus() {
            draw_focus_ring(ui.painter(), rect, CornerRadius::same(RADIUS_BUTTON));
        }
        let ir = Rect::from_center_size(rect.center(), vec2(ICON_INLINE, ICON_INLINE));
        paint_icon(ui.painter(), ir, IconKind::ArrowLeft, TEXT_PRIMARY);
        if resp.clicked() {
            go_back = true;
        }

        ui.label(text_title(title));
    });
    go_back
}

pub fn preview_slider(
    ui: &mut Ui,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    display_text: &str,
) -> (bool, bool) {
    let mut changed = false;
    let mut committed = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let before = *value;
        let resp = ui.add(
            egui::Slider::new(value, range)
                .step_by(step)
                .show_value(false)
                .trailing_fill(true),
        );
        let interacted = resp.dragged()
            || resp.drag_stopped()
            || resp.clicked()
            || resp.has_focus()
            || resp.lost_focus();
        let value_moved = (*value - before).abs() > 1e-9;

        if interacted && resp.changed() && value_moved {
            changed = true;
        }
        if resp.drag_stopped() || (changed && !resp.dragged()) {
            committed = true;
        }
        if !interacted {
            *value = before;
        }
        ui.allocate_ui_with_layout(
            vec2(68.0, BUTTON_HEIGHT),
            egui::Layout::right_to_left(Align::Center),
            |ui| {
                ui.label(text_row_title(display_text));
            },
        );
    });

    (changed, committed)
}

pub fn small_meter_row(ui: &mut Ui, label: &str, value_text: &str, frac: f32, deadzone: f32, accent: Color32) {
    ui.horizontal(|ui| {
        ui.label(text_note(label));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value_text)
                    .font(font_semibold(FONT_NOTE))
                    .color(TEXT_PRIMARY),
            );
        });
    });
    ui.add_space(4.0);
    live_threshold_bar(ui, frac, deadzone, true, accent, BAR_TRACK_DARK);
}

#[allow(dead_code)]
pub fn align2_center() -> Align2 {
    Align2::CENTER_CENTER
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{self, Language};

    #[test]
    fn error_banner_reserves_button_space_and_wraps_cleanly() {
        let ctx = egui::Context::default();
        configure_context(&ctx);

        for &width in &[WINDOW_DEFAULT[0], WINDOW_MIN[0]] {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 480.0));
            let content_limit = width - PAGE_MARGIN;

            for &lang in Language::ALL {
                let s = i18n::strings(lang);
                let mut banner_rect = Rect::NOTHING;
                let mut btn_rect = Rect::NOTHING;

                let raw = egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                };
                let _ = ctx.run_ui(raw, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::NONE)
                        .show(ui, |ui| {
                            centered_content(ui, |ui| {
                                let before = ui.cursor().top();
                                let clicked = error_banner(
                                    ui,
                                    &s.errors.config_parse_failed,
                                    Some(&s.errors.action_reset_defaults),
                                );
                                assert!(!clicked);
                                banner_rect = ui.min_rect();
                                assert!(banner_rect.bottom() > before);
                                let bw = neutral_button_width(ui, &s.errors.action_reset_defaults);
                                btn_rect = Rect::from_min_size(
                                    pos2(banner_rect.right() - 12.0 - bw, banner_rect.top()),
                                    vec2(bw, BUTTON_HEIGHT),
                                );
                            });
                        });
                });

                assert!(
                    banner_rect.right() <= content_limit + 1.0,
                    "banner overflowed right edge for {lang:?} at width {width}: {} > {}",
                    banner_rect.right(),
                    content_limit
                );
                assert!(
                    btn_rect.left() > banner_rect.left() + ICON_INLINE + 80.0,
                    "banner left too little text space for {lang:?} at width {width}"
                );
            }
        }
    }
}
