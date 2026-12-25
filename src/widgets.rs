//! Small building blocks shared by every tab: section cards, the toggle
//! switch and labeled rows. Copy these patterns when you add your own
//! controls so new tabs look like the rest of the app.

use eframe::egui;

use crate::theme::{lerp_color, UiTheme};

pub const CARD_RADIUS: f32 = 6.0;
pub const CARD_PADDING: f32 = 12.0;
pub const CARD_SPACING: f32 = 10.0;
/// Horizontal inset of the page body from the panel edge, so card borders
/// and corners are not cut off against the clip edge.
pub const PANEL_INSET: f32 = 6.0;
pub const TOGGLE_WIDTH: f32 = 36.0;
pub const LABEL_WIDTH: f32 = 128.0;

/// A titled section card. Everything on a tab lives inside one of these.
pub fn card<R>(
    ui: &mut egui::Ui,
    theme: UiTheme,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let frame = egui::Frame::none()
        .fill(theme.card)
        .stroke(egui::Stroke::new(1.0_f32, theme.border))
        .rounding(CARD_RADIUS)
        .inner_margin(egui::Margin::same(CARD_PADDING));
    let result = frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.label(
                    egui::RichText::new(title)
                        .color(theme.text)
                        .size(13.0)
                        .strong(),
                );
                ui.add_space(8.0);
            }
            add_contents(ui)
        })
        .inner;
    ui.add_space(CARD_SPACING);
    result
}

/// The animated on/off switch used instead of a plain checkbox.
pub fn toggle_ui(ui: &mut egui::Ui, theme: UiTheme, on: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(TOGGLE_WIDTH, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_with_time(response.id, *on, 0.15);
        let bg_color = lerp_color(theme.control, theme.accent, how_on);
        let radius = 0.5 * rect.height();
        let track_stroke =
            egui::Stroke::new(1.0_f32, lerp_color(theme.border, theme.accent, how_on));
        ui.painter().rect(rect, radius, bg_color, track_stroke);

        let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let knob_color = lerp_color(theme.muted, theme.accent_text, how_on);
        ui.painter().circle_filled(
            egui::pos2(knob_x, rect.center().y),
            radius - 3.0,
            knob_color,
        );
    }

    response
}

/// One settings row: a fixed-width label on the left, your control after it.
pub fn row<R>(
    ui: &mut egui::Ui,
    theme: UiTheme,
    label: &str,
    add_control: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(LABEL_WIDTH, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(egui::RichText::new(label).color(theme.muted).size(12.5));
            },
        );
        add_control(ui)
    })
    .inner
}
