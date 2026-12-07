//! The floating quick-action popup (Spotlight / PowerToys-Run style).

use eframe::egui::{self, Align, Align2, FontId, Layout, RichText, Sense, Vec2};

use crate::app::Shared;
use crate::config::Preset;
use crate::ui as ui_mod;
use crate::ui::theme;

pub const WIDTH: i32 = 580;
pub const HEIGHT: i32 = 268;

/// Draw the popup. Returns `true` when it should be dismissed.
pub fn show(ui: &mut egui::Ui, state: &mut Shared, hotkey_error: Option<&str>) -> bool {
    let mut dismiss = false;
    let active = state.status.clamshell;
    let preset = state.settings.preset;

    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        return true;
    }

    egui::Frame::NONE
        .fill(theme::CARD)
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Header — doubles as a drag handle.
            let (header, drag) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::drag());
            if drag.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            ui_mod::brand_mark(
                ui,
                egui::pos2(header.left() + 10.0, header.center().y),
                20.0,
            );
            ui.painter().text(
                egui::pos2(header.left() + 28.0, header.center().y),
                Align2::LEFT_CENTER,
                "CLAMSHELL MODE",
                FontId::monospace(10.0),
                theme::DIM,
            );

            // Status pill, right aligned.
            let (text, color) = if active {
                ("Active", theme::SUCCESS)
            } else {
                ("Standby", theme::DIM)
            };
            let galley =
                ui.painter()
                    .layout_no_wrap(text.to_string(), FontId::proportional(10.5), color);
            let pill = egui::Rect::from_min_size(
                egui::pos2(
                    header.right() - galley.size().x - 34.0,
                    header.center().y - 10.0,
                ),
                Vec2::new(galley.size().x + 28.0, 20.0),
            );
            ui.painter()
                .rect_filled(pill, ui_mod::radius(10), theme::CHIP);
            ui.painter()
                .circle_filled(egui::pos2(pill.left() + 10.0, pill.center().y), 3.0, color);
            ui.painter().galley(
                egui::pos2(pill.left() + 18.0, pill.center().y - galley.size().y / 2.0),
                galley,
                color,
            );

            ui.add_space(14.0);
            ui.label(RichText::new(preset.title()).size(20.0).color(theme::TEXT));
            ui.add_space(1.0);
            ui.label(
                RichText::new(preset.summary())
                    .size(11.5)
                    .color(theme::MUTED),
            );

            if let Some(error) = &state.error {
                ui.add_space(6.0);
                ui.label(RichText::new(error.clone()).size(10.5).color(theme::DANGER));
            } else if let Some(err) = hotkey_error {
                ui.add_space(6.0);
                ui.label(RichText::new(err).size(10.5).color(theme::ACCENT));
            }

            ui.add_space(14.0);
            let label = if active {
                "Deactivate Clamshell Mode"
            } else {
                "Activate Stealth Clamshell"
            };
            let width = ui.available_width();
            if ui_mod::primary_button_w(ui, label, width).clicked() {
                state.toggle();
                dismiss = true;
            }
            if !dismiss && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                state.toggle();
                dismiss = true;
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (index, option) in Preset::ALL.iter().enumerate() {
                    let selected = preset == *option;
                    let text = format!("{}  {}", index + 1, option.title());
                    let color = if selected { theme::TEXT } else { theme::MUTED };
                    let galley = ui.painter().layout_no_wrap(
                        text,
                        FontId::proportional(10.5),
                        color,
                    );
                    let (rect, response) = ui.allocate_exact_size(
                        Vec2::new(galley.size().x + 18.0, 24.0),
                        Sense::click(),
                    );
                    let fill = if selected {
                        theme::CHIP
                    } else if response.hovered() {
                        theme::CARD_HOVER
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, ui_mod::radius(7), fill);
                    if selected {
                        ui.painter().rect_stroke(
                            rect,
                            ui_mod::radius(7),
                            egui::Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.6)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    ui.painter().galley(
                        rect.center() - galley.size() / 2.0,
                        galley,
                        color,
                    );
                    if response.clicked() {
                        state.set_preset(*option);
                    }
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("Esc to dismiss").size(10.0).color(theme::DIM));
                });
            });
        });

    dismiss
}
