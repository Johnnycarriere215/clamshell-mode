//! Dashboard UI: sidebar navigation, content pages and shared components.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, Rect, Response, RichText,
    Sense, Stroke, Ui, UiBuilder, Vec2,
};

use crate::app::{Page, Shared, View};
use crate::config::{HotkeySpec, Preset, Topology};
use crate::display;
use crate::icon;
use crate::popup;

pub const WINDOW_W: i32 = 1120;
pub const WINDOW_H: i32 = 764;
pub const WINDOW_MIN_W: i32 = 960;
pub const WINDOW_MIN_H: i32 = 640;

const SIDEBAR_W: f32 = 212.0;
const TITLEBAR_H: f32 = 48.0;
const PAGE_MARGIN: f32 = 32.0;
const NAV_H: f32 = 38.0;

pub mod theme {
    use eframe::egui::Color32;

    pub const BG: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
    pub const SIDEBAR: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
    pub const CARD: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
    pub const CARD_HOVER: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
    pub const CARD_ACTIVE: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
    pub const CHIP: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
    pub const BORDER: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2E);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x3C, 0x3C, 0x3C);
    pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
    pub const MUTED: Color32 = Color32::from_rgb(0xA6, 0xA6, 0xA6);
    pub const DIM: Color32 = Color32::from_rgb(0x6E, 0x6E, 0x6E);
    pub const ACCENT: Color32 = Color32::from_rgb(0xF0, 0xA6, 0x2B);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x4D);
    pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1A, 0x12, 0x05);
    pub const SUCCESS: Color32 = Color32::from_rgb(0x5C, 0xC9, 0x8D);
    pub const DANGER: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);
    pub const INFO: Color32 = Color32::from_rgb(0x7F, 0xB4, 0xCA);
    pub const PAPER: Color32 = Color32::from_rgb(0xE8, 0xE2, 0xCE);
    pub const TRACK: Color32 = Color32::from_rgb(0x35, 0x35, 0x35);
}

// ---------------------------------------------------------------------------
// Global style
// ---------------------------------------------------------------------------

pub fn apply_style(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = theme::BG;
        visuals.window_fill = theme::CARD;
        visuals.extreme_bg_color = Color32::from_rgb(0x0F, 0x0F, 0x0F);
        visuals.faint_bg_color = theme::CARD;
        visuals.override_text_color = Some(theme::TEXT);
        visuals.selection.bg_fill = theme::ACCENT.gamma_multiply(0.25);
        visuals.selection.stroke = Stroke::new(1.0, theme::ACCENT);
        visuals.hyperlink_color = theme::ACCENT;
        visuals.window_stroke = Stroke::new(1.0, theme::BORDER);

        let w = &mut visuals.widgets;
        w.noninteractive.bg_fill = theme::CARD;
        w.noninteractive.weak_bg_fill = theme::CARD;
        w.noninteractive.bg_stroke = Stroke::new(1.0, theme::BORDER);
        w.noninteractive.fg_stroke = Stroke::new(1.0, theme::MUTED);
        w.noninteractive.corner_radius = CornerRadius::same(8);

        w.inactive.bg_fill = theme::CARD_HOVER;
        w.inactive.weak_bg_fill = theme::CARD;
        w.inactive.bg_stroke = Stroke::new(1.0, theme::BORDER);
        w.inactive.fg_stroke = Stroke::new(1.0, theme::TEXT);
        w.inactive.corner_radius = CornerRadius::same(8);

        w.hovered.bg_fill = Color32::from_rgb(0x2F, 0x2F, 0x2F);
        w.hovered.weak_bg_fill = theme::CARD_HOVER;
        w.hovered.bg_stroke = Stroke::new(1.0, theme::BORDER_STRONG);
        w.hovered.fg_stroke = Stroke::new(1.0, theme::TEXT);
        w.hovered.corner_radius = CornerRadius::same(8);

        w.active.bg_fill = Color32::from_rgb(0x38, 0x38, 0x38);
        w.active.weak_bg_fill = Color32::from_rgb(0x33, 0x33, 0x33);
        w.active.bg_stroke = Stroke::new(1.0, theme::ACCENT);
        w.active.fg_stroke = Stroke::new(1.0, theme::TEXT);
        w.active.corner_radius = CornerRadius::same(8);

        w.open.bg_fill = theme::CARD_HOVER;
        w.open.bg_stroke = Stroke::new(1.0, theme::BORDER_STRONG);
        w.open.corner_radius = CornerRadius::same(8);

        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size.y = 24.0;
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.scroll.floating = true;
        style.animation_time = 0.16;
        style.text_styles = [
            (egui::TextStyle::Heading, FontId::proportional(22.0)),
            (egui::TextStyle::Body, FontId::proportional(13.0)),
            (egui::TextStyle::Button, FontId::proportional(13.0)),
            (egui::TextStyle::Monospace, FontId::monospace(12.0)),
            (egui::TextStyle::Small, FontId::proportional(11.0)),
        ]
        .into();
    });
}

// ---------------------------------------------------------------------------
// Primitives
// ---------------------------------------------------------------------------

pub fn radius(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

fn fill_rounded(ui: &Ui, rect: Rect, r: u8, fill: Color32, border: Color32) {
    ui.painter().rect_filled(rect, radius(r), border);
    if rect.width() > 2.0 && rect.height() > 2.0 {
        ui.painter()
            .rect_filled(rect.shrink(1.0), radius(r.saturating_sub(1)), fill);
    }
}

fn focus_ring(ui: &Ui, rect: Rect, r: u8, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            radius(r),
            Stroke::new(1.5, theme::ACCENT),
            egui::StrokeKind::Outside,
        );
    }
}

fn activated(ui: &Ui, response: &Response) -> bool {
    if response.clicked() {
        return true;
    }
    response.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space))
}

pub fn card_resp<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::NONE
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(radius(14))
        .inner_margin(Margin::same(20))
        .show(ui, add)
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_resp(ui, add).inner
}

fn section_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(14.0).color(theme::TEXT));
    ui.add_space(2.0);
}

fn caption(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(theme::MUTED));
}

fn page_header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(26.0).color(theme::TEXT));
    ui.add_space(2.0);
    ui.label(RichText::new(subtitle).size(12.5).color(theme::MUTED));
    ui.add_space(24.0);
}

pub fn status_dot(ui: &mut Ui, color: Color32, filled: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
    if filled {
        ui.painter().circle_filled(rect.center(), 4.5, color);
    } else {
        ui.painter()
            .circle_stroke(rect.center(), 4.0, Stroke::new(1.2, color));
    }
}

/// Small rounded metadata token.
pub fn chip(ui: &mut Ui, text: &str, dot: Option<Color32>) {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), FontId::proportional(11.5), theme::MUTED);
    let pad = if dot.is_some() { 30.0 } else { 20.0 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + pad, 24.0), Sense::hover());
    fill_rounded(ui, rect, 8, theme::CHIP, theme::BORDER);
    let mut x = rect.left() + 10.0;
    if let Some(color) = dot {
        ui.painter()
            .circle_filled(egui::pos2(x + 3.0, rect.center().y), 3.0, color);
        x += 12.0;
    }
    ui.painter().galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        theme::MUTED,
    );
}

/// Keyboard key token.
pub fn keycap(ui: &mut Ui, text: &str) {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), FontId::monospace(10.5), theme::TEXT);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 12.0, 20.0), Sense::hover());
    fill_rounded(ui, rect, 5, Color32::from_rgb(0x2B, 0x2B, 0x2B), theme::BORDER_STRONG);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        theme::TEXT,
    );
}

fn hotkey_keycaps(ui: &mut Ui, spec: &HotkeySpec) {
    for part in spec.display().split(" + ") {
        keycap(ui, part.trim());
    }
}

pub fn switch(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
    if activated(ui, &response) {
        *on = !*on;
        response.mark_changed();
        response.request_focus();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let track = if *on {
        theme::ACCENT
    } else if response.hovered() {
        Color32::from_rgb(0x40, 0x40, 0x40)
    } else {
        theme::TRACK
    };
    ui.painter().rect_filled(rect, radius(11), track);
    let x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), 8.0, Color32::from_rgb(0xFA, 0xFA, 0xFA));
    focus_ring(ui, rect, 11, &response);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub fn toggle_row(ui: &mut Ui, title: &str, subtitle: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(13.0).color(theme::TEXT));
            ui.add_space(1.0);
            ui.label(RichText::new(subtitle).size(11.5).color(theme::MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if switch(ui, value).changed() {
                changed = true;
            }
        });
    });
    changed
}

/// Amber filled action button.
pub fn primary_button_w(ui: &mut Ui, text: &str, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let fill = if pressed {
        theme::ACCENT
    } else if hovered {
        theme::ACCENT_HOVER
    } else {
        theme::ACCENT
    };
    ui.painter().rect_filled(rect, radius(10), fill);
    if hovered {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            radius(10),
            Stroke::new(1.0, Color32::from_white_alpha(40)),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.5),
        theme::ON_ACCENT,
    );
    focus_ring(ui, rect, 10, &response);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Outlined secondary button, sized to its label.
pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), FontId::proportional(12.5), theme::TEXT);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(galley.size().x + 32.0, 34.0),
        Sense::click(),
    );
    let hovered = response.hovered();
    fill_rounded(
        ui,
        rect,
        9,
        if hovered { theme::CARD_HOVER } else { Color32::TRANSPARENT },
        if hovered { theme::BORDER_STRONG } else { theme::BORDER },
    );
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        theme::TEXT,
    );
    focus_ring(ui, rect, 9, &response);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Segmented choice control.
pub fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    options: &[(T, &str)],
    selected: T,
    width: f32,
) -> Option<T> {
    let count = options.len() as f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    ui.painter().rect_filled(rect, radius(8), theme::BG);
    let segment_w = width / count;
    let mut picked = None;
    for (index, (value, label)) in options.iter().enumerate() {
        let segment = Rect::from_min_size(
            egui::pos2(rect.left() + index as f32 * segment_w, rect.top()),
            Vec2::new(segment_w, rect.height()),
        );
        let response = ui.interact(
            segment,
            ui.scope_id().with(("segment", index)),
            Sense::click(),
        );
        let on = *value == selected;
        if on {
            ui.painter()
                .rect_filled(segment.shrink(3.0), radius(6), theme::CARD);
        } else if response.hovered() {
            ui.painter()
                .rect_filled(segment.shrink(3.0), radius(6), theme::CARD_HOVER);
        }
        ui.painter().text(
            segment.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(11.5),
            if on { theme::TEXT } else { theme::MUTED },
        );
        if activated(ui, &response) {
            picked = Some(*value);
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    picked
}

// ---------------------------------------------------------------------------
// Icons (drawn, so no icon font is required)
// ---------------------------------------------------------------------------

fn nav_icon(ui: &Ui, page: Page, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = 7.0;
    let stroke = Stroke::new(1.4, color);
    let p = ui.painter();
    match page {
        Page::Home => {
            let points = vec![
                egui::pos2(c.x - r, c.y + r * 0.95),
                egui::pos2(c.x - r, c.y - r * 0.15),
                c - Vec2::new(0.0, r * 0.95),
                egui::pos2(c.x + r, c.y - r * 0.15),
                egui::pos2(c.x + r, c.y + r * 0.95),
            ];
            p.add(egui::Shape::line(points, stroke));
        }
        Page::Modes => {
            for i in 0..3 {
                let y = c.y - r * 0.7 + i as f32 * r * 0.7;
                p.line_segment(
                    [egui::pos2(c.x - r * 0.9, y), egui::pos2(c.x + r * 0.9, y)],
                    stroke,
                );
            }
        }
        Page::Displays => {
            let screen = Rect::from_center_size(
                c - Vec2::new(0.0, r * 0.25),
                Vec2::new(r * 1.9, r * 1.35),
            );
            p.rect_stroke(screen, radius(2), stroke, egui::StrokeKind::Inside);
            p.line_segment(
                [
                    egui::pos2(c.x, screen.bottom()),
                    egui::pos2(c.x, c.y + r * 0.85),
                ],
                stroke,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - r * 0.55, c.y + r * 0.85),
                    egui::pos2(c.x + r * 0.55, c.y + r * 0.85),
                ],
                stroke,
            );
        }
        Page::Settings => {
            p.circle_stroke(c, r * 0.5, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(angle.cos(), angle.sin());
                p.line_segment([c + dir * r * 0.68, c + dir * r], stroke);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Brand mark
// ---------------------------------------------------------------------------

pub fn brand_mark(ui: &Ui, center: egui::Pos2, size: f32) {
    let tile = Rect::from_center_size(center, Vec2::splat(size));
    let r = (size * 0.26).round().max(3.0) as u8;
    ui.painter().rect_filled(tile, radius(r), theme::PAPER);
    icon::paint(ui, tile.shrink(size * 0.07));
}

// ---------------------------------------------------------------------------
// Window chrome
// ---------------------------------------------------------------------------

fn titlebar(ui: &mut Ui, width: f32) -> (bool, bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, TITLEBAR_H), Sense::hover());
    let mut minimize = false;
    let mut close = false;

    let drag_rect = Rect::from_min_max(
        rect.left_top(),
        egui::pos2(rect.right() - 92.0, rect.bottom()),
    );
    let drag = ui.interact(drag_rect, ui.scope_id().with("titlebar-drag"), Sense::drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

    brand_mark(ui, egui::pos2(rect.left() + 22.0, rect.center().y), 20.0);
    ui.painter().text(
        egui::pos2(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        "ClamShell Mode",
        FontId::proportional(13.0),
        theme::TEXT,
    );

    for (index, kind) in ["min", "close"].iter().enumerate() {
        let center = egui::pos2(
            rect.right() - 24.0 - (1 - index) as f32 * 34.0,
            rect.center().y,
        );
        let hit = Rect::from_center_size(center, Vec2::splat(30.0));
        let response = ui.interact(hit, ui.scope_id().with(("winbtn", kind)), Sense::click());
        if response.hovered() {
            let bg = if *kind == "close" {
                Color32::from_rgb(0x3A, 0x1F, 0x1F)
            } else {
                Color32::from_rgb(0x2B, 0x2B, 0x2B)
            };
            ui.painter().rect_filled(hit, radius(8), bg);
        }
        let color = if response.hovered() {
            Color32::WHITE
        } else {
            theme::MUTED
        };
        if *kind == "min" {
            ui.painter().line_segment(
                [
                    egui::pos2(center.x - 5.0, center.y),
                    egui::pos2(center.x + 5.0, center.y),
                ],
                Stroke::new(1.5, color),
            );
        } else {
            ui.painter().line_segment(
                [
                    egui::pos2(center.x - 4.5, center.y - 4.5),
                    egui::pos2(center.x + 4.5, center.y + 4.5),
                ],
                Stroke::new(1.5, color),
            );
            ui.painter().line_segment(
                [
                    egui::pos2(center.x + 4.5, center.y - 4.5),
                    egui::pos2(center.x - 4.5, center.y + 4.5),
                ],
                Stroke::new(1.5, color),
            );
        }
        if activated(ui, &response) {
            if *kind == "min" {
                minimize = true;
            } else {
                close = true;
            }
            response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
    }

    ui.painter().line_segment(
        [
            egui::pos2(rect.left(), rect.bottom()),
            egui::pos2(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0, theme::BORDER),
    );
    (minimize, close)
}

fn sidebar(ui: &mut Ui, area: Rect, state: &mut Shared) {
    ui.painter().rect_filled(area, radius(0), theme::SIDEBAR);
    ui.painter().line_segment(
        [area.right_top(), area.right_bottom()],
        Stroke::new(1.0, theme::BORDER),
    );

    let items = [
        (Page::Home, "Home"),
        (Page::Modes, "Modes"),
        (Page::Displays, "Displays"),
        (Page::Settings, "Settings"),
    ];

    ui.scope_builder(
        UiBuilder::new()
            .max_rect(area)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.add_space(10.0);
            for (page, label) in items {
                let (row, _) = ui.allocate_exact_size(Vec2::new(area.width(), NAV_H), Sense::hover());
                let inner = Rect::from_min_size(
                    egui::pos2(row.left() + 10.0, row.top() + 1.0),
                    Vec2::new(area.width() - 20.0, NAV_H - 2.0),
                );
                let response = ui.interact(inner, ui.scope_id().with(("nav", label)), Sense::click());
                let selected = state.page == page;
                if selected {
                    ui.painter().rect_filled(inner, radius(8), theme::CARD_ACTIVE);
                    let bar = Rect::from_min_size(
                        egui::pos2(inner.left(), inner.top() + 8.0),
                        Vec2::new(3.0, inner.height() - 16.0),
                    );
                    ui.painter().rect_filled(bar, radius(2), theme::ACCENT);
                } else if response.hovered() {
                    ui.painter().rect_filled(inner, radius(8), theme::CARD);
                }

                nav_icon(
                    ui,
                    page,
                    Rect::from_center_size(
                        egui::pos2(inner.left() + 22.0, inner.center().y),
                        Vec2::splat(18.0),
                    ),
                    if selected { theme::TEXT } else { theme::MUTED },
                );
                ui.painter().text(
                    egui::pos2(inner.left() + 40.0, inner.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(13.0),
                    if selected { theme::TEXT } else { theme::MUTED },
                );
                if activated(ui, &response) {
                    state.page = page;
                }
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }

            // Status pill pinned to the bottom of the sidebar.
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                ui.add_space(12.0);
                let (pill, _) = ui.allocate_exact_size(
                    Vec2::new(area.width() - 20.0, 34.0),
                    Sense::hover(),
                );
                fill_rounded(ui, pill, 8, theme::CARD, theme::BORDER);
                let active = state.status.clamshell;
                ui.painter().circle_filled(
                    egui::pos2(pill.left() + 16.0, pill.center().y),
                    4.0,
                    if active { theme::SUCCESS } else { theme::DIM },
                );
                ui.painter().text(
                    egui::pos2(pill.left() + 28.0, pill.center().y),
                    Align2::LEFT_CENTER,
                    if active { "Active" } else { "Standby" },
                    FontId::proportional(12.0),
                    theme::TEXT,
                );
                ui.painter().text(
                    egui::pos2(pill.right() - 10.0, pill.center().y),
                    Align2::RIGHT_CENTER,
                    state.settings.preset.title(),
                    FontId::proportional(10.5),
                    theme::DIM,
                );
                ui.add_space(10.0);
            });
        },
    );
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

pub fn dashboard(ui: &mut Ui, state: &mut Shared, hotkey_error: Option<&str>) {
    let width = ui.available_width();
    let (minimize, close) = titlebar(ui, width);
    if minimize {
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
    if close {
        state.show_window = false;
    }

    let body = ui.available_rect_before_wrap();
    let sidebar_area = Rect::from_min_size(body.min, Vec2::new(SIDEBAR_W, body.height()));
    let content_area = Rect::from_min_max(
        egui::pos2(body.left() + SIDEBAR_W, body.top()),
        body.max,
    );

    sidebar(ui, sidebar_area, state);

    ui.scope_builder(UiBuilder::new().max_rect(content_area), |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::symmetric(PAGE_MARGIN as i8, 24))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match state.page {
                            Page::Home => page_home(ui, state, hotkey_error),
                            Page::Modes => page_modes(ui, state),
                            Page::Displays => page_displays(ui, state),
                            Page::Settings => page_settings(ui, state, hotkey_error),
                        }
                        ui.add_space(24.0);
                    });
            });
    });
}

// ---------------------------------------------------------------------------
// Home
// ---------------------------------------------------------------------------

fn page_home(ui: &mut Ui, state: &mut Shared, hotkey_error: Option<&str>) {
    page_header(
        ui,
        "Home",
        "Lid-close behaviour, display topology and the blackout curtain.",
    );

    let active = state.status.clamshell;
    let preset = state.settings.preset;
    let lid = state.status.lid;
    let monitors = state.status.monitors.len();
    let external = display::external_count(&state.status.monitors);

    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    status_dot(
                        ui,
                        if active { theme::SUCCESS } else { theme::DIM },
                        active,
                    );
                    ui.label(
                        RichText::new(if active {
                            "Clamshell mode · Active"
                        } else {
                            "Clamshell mode · Standby"
                        })
                        .size(15.0)
                        .color(theme::TEXT),
                    );
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(preset.summary())
                        .size(12.0)
                        .color(theme::MUTED),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    chip(
                        ui,
                        &format!("Lid · {}", crate::power::label(lid.ac)),
                        Some(if lid.ac == Some(crate::power::LID_DO_NOTHING) {
                            theme::SUCCESS
                        } else {
                            theme::DIM
                        }),
                    );
                    chip(
                        ui,
                        &format!("Battery · {}", crate::power::label(lid.dc)),
                        None,
                    );
                    chip(
                        ui,
                        &format!("{monitors} monitors · {external} external"),
                        Some(if external > 0 { theme::INFO } else { theme::ACCENT }),
                    );
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Press").size(11.0).color(theme::DIM));
                    hotkey_keycaps(ui, &state.settings.hotkey.clone());
                    ui.label(
                        RichText::new("anytime for the quick popup.")
                            .size(11.0)
                            .color(theme::DIM),
                    );
                });
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if active { "Deactivate" } else { "Activate" };
                if primary_button_w(ui, label, 168.0).clicked() {
                    state.toggle();
                }
            });
        });
    });

    if let Some(error) = state.error.clone() {
        ui.add_space(12.0);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                status_dot(ui, theme::DANGER, true);
                ui.label(
                    RichText::new(error.clone())
                        .size(12.0)
                        .color(theme::DANGER),
                );
            });
            if !state.status.elevated {
                ui.add_space(8.0);
                if secondary_button(ui, "Restart as administrator").clicked() {
                    if let Err(e) = crate::power::restart_elevated() {
                        state.error = Some(e);
                    }
                }
            }
        });
    }
    if let Some(err) = hotkey_error {
        ui.add_space(12.0);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                status_dot(ui, theme::ACCENT, true);
                ui.label(RichText::new(err).size(12.0).color(theme::MUTED));
            });
        });
    }

    ui.add_space(12.0);
    ui.columns(2, |columns| {
        card(&mut columns[0], |ui| {
            section_title(ui, "Quick popup");
            caption(ui, "A floating action window for the display you're on.");
            ui.add_space(12.0);
            if secondary_button(ui, "Open popup").clicked() {
                state.view = View::Popup;
                state.show_window = true;
                crate::win::show_popup(popup::WIDTH, popup::HEIGHT);
            }
        });

        card(&mut columns[1], |ui| {
            section_title(ui, "Lid-close policy");
            caption(ui, "Which power action a closed lid triggers in Windows.");
            ui.add_space(12.0);
            if secondary_button(ui, "Open power settings").clicked() {
                crate::win::open_power_settings();
            }
        });
    });

    ui.add_space(12.0);
    card(ui, |ui| {
        ui.horizontal(|ui| {
            section_title(ui, "Recent activity");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !state.log.is_empty()
                    && secondary_button(ui, "Open settings").clicked()
                {
                    state.page = Page::Settings;
                }
            });
        });
        ui.add_space(8.0);
        if state.log.is_empty() {
            caption(ui, "Nothing yet — activate clamshell mode to record what changes.");
        } else {
            for line in state.log.iter().rev().take(4) {
                ui.horizontal(|ui| {
                    status_dot(ui, theme::BORDER_STRONG, true);
                    ui.label(
                        RichText::new(line)
                            .size(11.5)
                            .monospace()
                            .color(theme::MUTED),
                    );
                });
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Modes
// ---------------------------------------------------------------------------

fn page_modes(ui: &mut Ui, state: &mut Shared) {
    page_header(
        ui,
        "Modes",
        "Choose what the hotkey and the tray toggle actually do.",
    );

    for option in Preset::ALL {
        let selected = state.settings.preset == option;
        if preset_row(ui, option, selected).clicked() {
            state.set_preset(option);
        }
        ui.add_space(8.0);
    }

    ui.add_space(12.0);
    card(ui, |ui| {
        section_title(ui, "Safety");
        ui.add_space(4.0);
        let mut auto_revert = state.settings.auto_revert;
        if toggle_row(
            ui,
            "Auto-revert when the external display disappears",
            "Restores the lid action to \"Sleep\" if the last external monitor is unplugged.",
            &mut auto_revert,
        ) {
            state.settings.auto_revert = auto_revert;
            state.save();
        }
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Display topology on deactivate")
                        .size(13.0)
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new("Applied when clamshell mode is switched off.")
                        .size(11.5)
                        .color(theme::MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let options = [
                    (Topology::Internal, "Internal"),
                    (Topology::Duplicate, "Duplicate"),
                    (Topology::Extend, "Extend"),
                    (Topology::External, "External"),
                ];
                if let Some(picked) =
                    segmented(ui, &options, state.settings.restore_topology, 380.0)
                {
                    state.settings.restore_topology = picked;
                    state.save();
                }
            });
        });
    });

}

fn preset_row(ui: &mut Ui, option: Preset, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 88.0), Sense::click());
    let hovered = response.hovered();
    let fill = if selected {
        theme::CARD_ACTIVE
    } else if hovered {
        theme::CARD_HOVER
    } else {
        theme::CARD
    };
    let border = if selected {
        theme::ACCENT.gamma_multiply(0.65)
    } else {
        theme::BORDER
    };
    fill_rounded(ui, rect, 12, fill, border);
    focus_ring(ui, rect, 12, &response);

    let center_y = rect.top() + 26.0;
    let radio = egui::pos2(rect.left() + 22.0, center_y);
    if selected {
        ui.painter().circle_filled(radio, 6.5, theme::ACCENT);
        ui.painter().circle_filled(radio, 2.5, theme::CARD);
    } else {
        ui.painter()
            .circle_stroke(radio, 6.0, Stroke::new(1.4, theme::BORDER_STRONG));
    }

    ui.painter().text(
        egui::pos2(rect.left() + 40.0, center_y),
        Align2::LEFT_CENTER,
        option.title(),
        FontId::proportional(14.0),
        theme::TEXT,
    );

    if let Some(badge) = option.badge() {
        let galley = ui.painter().layout_no_wrap(
            badge.to_string(),
            FontId::proportional(9.0),
            theme::ACCENT,
        );
        let title_width = ui
            .painter()
            .layout_no_wrap(
                option.title().to_string(),
                FontId::proportional(14.0),
                theme::TEXT,
            )
            .size()
            .x;
        let chip_rect = Rect::from_min_size(
            egui::pos2(
                rect.left() + 48.0 + title_width,
                center_y - 8.0,
            ),
            Vec2::new(galley.size().x + 14.0, 16.0),
        );
        ui.painter()
            .rect_filled(chip_rect, radius(4), theme::ACCENT.gamma_multiply(0.14));
        ui.painter().galley(
            chip_rect.center() - galley.size() / 2.0,
            galley,
            theme::ACCENT,
        );
    }

    let galley = ui.painter().layout(
        option.blurb().to_string(),
        FontId::proportional(11.5),
        theme::MUTED,
        width - 80.0,
    );
    ui.painter()
        .galley(egui::pos2(rect.left() + 40.0, center_y + 16.0), galley, theme::MUTED);

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

// ---------------------------------------------------------------------------
// Displays
// ---------------------------------------------------------------------------

fn page_displays(ui: &mut Ui, state: &mut Shared) {
    page_header(
        ui,
        "Displays",
        "Everything Windows reports right now, plus manual overrides.",
    );

    card(ui, |ui| {
        section_title(ui, "Connected monitors");
        ui.add_space(8.0);
        if state.status.monitors.is_empty() {
            caption(ui, "No monitors detected.");
        } else {
            for monitor in &state.status.monitors {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(monitor.device.clone())
                            .size(11.5)
                            .monospace()
                            .color(theme::TEXT),
                    );
                    chip(
                        ui,
                        monitor.kind(),
                        Some(if monitor.internal { theme::ACCENT } else { theme::SUCCESS }),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {}×{} at {},{}",
                            monitor.friendly, monitor.w, monitor.h, monitor.x, monitor.y
                        ))
                        .size(11.0)
                        .color(theme::DIM),
                    );
                });
            }
        }
    });

    ui.add_space(12.0);
    card(ui, |ui| {
        section_title(ui, "Switch topology");
        caption(ui, "Applies immediately — this is what clamshell mode sets automatically.");
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if secondary_button(ui, "Second screen only").clicked() {
                state.switch_topology(Topology::External);
            }
            if secondary_button(ui, "Duplicate").clicked() {
                state.switch_topology(Topology::Duplicate);
            }
            if secondary_button(ui, "Extend").clicked() {
                state.switch_topology(Topology::Extend);
            }
            if secondary_button(ui, "Internal only").clicked() {
                state.switch_topology(Topology::Internal);
            }
        });
    });

    ui.add_space(12.0);
    card(ui, |ui| {
        let showing = state.status.curtain;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                section_title(ui, "Blackout curtain");
                caption(
                    ui,
                    "A pure-black, click-through-free layer over the built-in panel only.",
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                chip(
                    ui,
                    if showing { "Visible" } else { "Hidden" },
                    Some(if showing { theme::ACCENT } else { theme::DIM }),
                );
                if secondary_button(ui, if showing { "Hide curtain" } else { "Show curtain" })
                    .clicked()
                {
                    state.toggle_curtain();
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

fn page_settings(ui: &mut Ui, state: &mut Shared, hotkey_error: Option<&str>) {
    page_header(ui, "Settings", "Hotkey, startup and elevation.");

    let mut save = false;

    card(ui, |ui| {
        section_title(ui, "Global hotkey");
        caption(ui, "Opens the quick popup from anywhere, even when minimised to the tray.");
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if state.recording {
                chip(ui, "Listening… press a combination", Some(theme::ACCENT));
                ui.label(RichText::new("Esc to cancel").size(11.0).color(theme::DIM));
            } else {
                hotkey_keycaps(ui, &state.settings.hotkey.clone());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if secondary_button(ui, "Reset").clicked() {
                    state.settings.hotkey = HotkeySpec::default();
                    state.recording = false;
                    save = true;
                }
                if secondary_button(ui, if state.recording { "Stop" } else { "Record" }).clicked() {
                    state.recording = !state.recording;
                }
            });
        });
        if state.recording {
            capture_hotkey(ui, state, &mut save);
        }
        if let Some(err) = hotkey_error {
            ui.add_space(8.0);
            ui.label(RichText::new(err).size(11.0).color(theme::ACCENT));
        }
    });

    ui.add_space(12.0);
    card(ui, |ui| {
        section_title(ui, "Startup");
        ui.add_space(6.0);
        if toggle_row(
            ui,
            "Start minimised to the tray",
            "Launch without showing this window.",
            &mut state.settings.start_minimized,
        ) {
            save = true;
        }
        ui.add_space(10.0);
        let mut autostart = state.settings.start_with_windows;
        if toggle_row(
            ui,
            "Start with Windows",
            "Run at sign-in through the current user's Run key.",
            &mut autostart,
        ) {
            match crate::win::set_autostart(autostart) {
                Ok(()) => {
                    state.settings.start_with_windows = autostart;
                    save = true;
                }
                Err(e) => state.error = Some(e),
            }
        }
    });

    ui.add_space(12.0);
    card(ui, |ui| {
        section_title(ui, "Session");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(if state.status.elevated {
                        "Running as administrator"
                    } else {
                        "Standard user session"
                    })
                    .size(13.0)
                    .color(if state.status.elevated {
                        theme::TEXT
                    } else {
                        theme::ACCENT
                    }),
                );
                ui.label(
                    RichText::new(if state.status.elevated {
                        "Lid-close policy can be written."
                    } else {
                        "Display switching works; lid-close policy is read-only."
                    })
                    .size(11.5)
                    .color(theme::MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !state.status.elevated
                    && secondary_button(ui, "Restart as administrator").clicked()
                {
                    if let Err(e) = crate::power::restart_elevated() {
                        state.error = Some(e);
                    }
                }
            });
        });
    });

    ui.add_space(12.0);
    card(ui, |ui| {
        section_title(ui, "Activity log");
        ui.add_space(8.0);
        if state.log.is_empty() {
            caption(ui, "No actions recorded yet.");
        } else {
            egui::ScrollArea::vertical()
                .max_height(160.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for line in state.log.iter().rev() {
                        ui.label(
                            RichText::new(line)
                                .size(11.0)
                                .monospace()
                                .color(theme::MUTED),
                        );
                    }
                });
        }
    });

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("ClamShell Mode 1.0.0")
                .size(10.5)
                .color(theme::DIM),
        );
        ui.label(
            RichText::new(crate::config::settings_path().display().to_string())
                .size(10.5)
                .monospace()
                .color(theme::DIM),
        );
    });

    if save {
        state.save();
    }
}

// ---------------------------------------------------------------------------
// Hotkey recorder
// ---------------------------------------------------------------------------

fn capture_hotkey(ui: &mut Ui, state: &mut Shared, save: &mut bool) {
    let events = ui.ctx().input(|i| i.events.clone());
    for event in events {
        if let egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        {
            if matches!(
                key,
                egui::Key::ControlLeft
                    | egui::Key::ControlRight
                    | egui::Key::AltLeft
                    | egui::Key::AltRight
                    | egui::Key::ShiftLeft
                    | egui::Key::ShiftRight
            ) {
                continue;
            }
            if key == egui::Key::Escape {
                state.recording = false;
                ui.ctx().request_repaint();
                continue;
            }
            let spec = HotkeySpec {
                ctrl: modifiers.ctrl,
                alt: modifiers.alt,
                shift: modifiers.shift,
                win: false,
                key: format!("{key:?}"),
            };
            if spec.has_modifier() && spec.to_code().is_some() {
                state.settings.hotkey = spec;
                state.recording = false;
                *save = true;
            } else {
                state.error =
                    Some("A global hotkey needs at least one modifier (Ctrl, Alt or Shift).".into());
                state.recording = false;
            }
            ui.ctx().request_repaint();
        }
    }
}
