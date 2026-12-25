//! Color themes.
//!
//! Every preset is seven colors: background, panel, card, border, accent,
//! text and muted. The rest of the palette (hover fills, subtle text, the
//! text color on top of the accent) is derived from those, the same way the
//! original Nztool OAR theme code does it. Add a preset by adding a variant,
//! a name and one token row.

use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePreset {
    Default,
    Lime,
    Gruvbox,
    Amber,
    Ice,
    Nord,
    Sakura,
    Forest,
    Midnight,
    Dracula,
    Catppuccin,
    TokyoNight,
}

impl ThemePreset {
    pub const ALL: &'static [ThemePreset] = &[
        ThemePreset::Default,
        ThemePreset::Lime,
        ThemePreset::Gruvbox,
        ThemePreset::Amber,
        ThemePreset::Ice,
        ThemePreset::Nord,
        ThemePreset::Sakura,
        ThemePreset::Forest,
        ThemePreset::Midnight,
        ThemePreset::Dracula,
        ThemePreset::Catppuccin,
        ThemePreset::TokyoNight,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ThemePreset::Default => "Default",
            ThemePreset::Lime => "Lime",
            ThemePreset::Gruvbox => "Gruvbox",
            ThemePreset::Amber => "Amber",
            ThemePreset::Ice => "Ice",
            ThemePreset::Nord => "Nord",
            ThemePreset::Sakura => "Sakura",
            ThemePreset::Forest => "Forest",
            ThemePreset::Midnight => "Midnight",
            ThemePreset::Dracula => "Dracula",
            ThemePreset::Catppuccin => "Catppuccin",
            ThemePreset::TokyoNight => "Tokyo Night",
        }
    }

    /// background, panel, card, border, accent, text, muted
    fn tokens(self) -> [[u8; 3]; 7] {
        match self {
            ThemePreset::Default => [
                [0x0d, 0x0d, 0x0d],
                [0x18, 0x18, 0x18],
                [0x16, 0x16, 0x16],
                [0x2a, 0x2a, 0x2a],
                [0xf0, 0xf0, 0xf0],
                [0xf0, 0xf0, 0xf0],
                [0xa9, 0xa9, 0xa9],
            ],
            ThemePreset::Lime => [
                [0x14, 0x14, 0x14],
                [0x1a, 0x1a, 0x1a],
                [0x19, 0x19, 0x19],
                [0x30, 0x30, 0x30],
                [0xd9, 0xff, 0x3a],
                [0xec, 0xec, 0xec],
                [0x8b, 0x8b, 0x8b],
            ],
            ThemePreset::Gruvbox => [
                [0x1d, 0x20, 0x21],
                [0x28, 0x28, 0x28],
                [0x32, 0x30, 0x2f],
                [0x50, 0x49, 0x45],
                [0xfa, 0xbd, 0x2f],
                [0xeb, 0xdb, 0xb2],
                [0xa8, 0x99, 0x84],
            ],
            ThemePreset::Amber => [
                [0x11, 0x10, 0x0d],
                [0x1a, 0x17, 0x11],
                [0x21, 0x1d, 0x14],
                [0x3a, 0x33, 0x22],
                [0xff, 0xb0, 0x00],
                [0xf1, 0xe5, 0xc8],
                [0x9b, 0x8d, 0x72],
            ],
            ThemePreset::Ice => [
                [0x0c, 0x11, 0x16],
                [0x11, 0x18, 0x20],
                [0x15, 0x1f, 0x29],
                [0x26, 0x36, 0x46],
                [0x7d, 0xd3, 0xfc],
                [0xe6, 0xf4, 0xff],
                [0x8e, 0xa4, 0xb7],
            ],
            ThemePreset::Nord => [
                [0x2e, 0x34, 0x40],
                [0x3b, 0x42, 0x52],
                [0x43, 0x4c, 0x5e],
                [0x4c, 0x56, 0x6a],
                [0x88, 0xc0, 0xd0],
                [0xec, 0xef, 0xf4],
                [0x81, 0xa1, 0xc1],
            ],
            ThemePreset::Sakura => [
                [0x1a, 0x12, 0x18],
                [0x22, 0x1a, 0x22],
                [0x2a, 0x20, 0x30],
                [0x4a, 0x35, 0x48],
                [0xf4, 0xa7, 0xb9],
                [0xfc, 0xe4, 0xec],
                [0xb0, 0x8a, 0x9a],
            ],
            ThemePreset::Forest => [
                [0x0d, 0x14, 0x10],
                [0x14, 0x1f, 0x18],
                [0x1a, 0x29, 0x20],
                [0x2d, 0x4a, 0x38],
                [0x6b, 0xcf, 0x8e],
                [0xe8, 0xf5, 0xec],
                [0x7a, 0x9a, 0x86],
            ],
            ThemePreset::Midnight => [
                [0x0f, 0x0e, 0x1a],
                [0x16, 0x15, 0x28],
                [0x1c, 0x1b, 0x32],
                [0x35, 0x34, 0x5a],
                [0x9d, 0x8d, 0xf1],
                [0xe8, 0xe6, 0xff],
                [0x88, 0x84, 0xa8],
            ],
            ThemePreset::Dracula => [
                [0x28, 0x2a, 0x36],
                [0x21, 0x22, 0x2c],
                [0x34, 0x37, 0x46],
                [0x44, 0x47, 0x5a],
                [0xbd, 0x93, 0xf9],
                [0xf8, 0xf8, 0xf2],
                [0x62, 0x72, 0xa4],
            ],
            ThemePreset::Catppuccin => [
                [0x1e, 0x1e, 0x2e],
                [0x18, 0x18, 0x25],
                [0x31, 0x32, 0x44],
                [0x45, 0x47, 0x5a],
                [0xcb, 0xa6, 0xf7],
                [0xcd, 0xd6, 0xf4],
                [0xa6, 0xad, 0xc8],
            ],
            ThemePreset::TokyoNight => [
                [0x1a, 0x1b, 0x26],
                [0x16, 0x16, 0x1e],
                [0x24, 0x28, 0x3b],
                [0x3b, 0x42, 0x61],
                [0x7a, 0xa2, 0xf7],
                [0xc0, 0xca, 0xf5],
                [0x56, 0x5f, 0x89],
            ],
        }
    }
}

#[derive(Clone, Copy)]
pub struct UiTheme {
    pub background: egui::Color32,
    pub sidebar: egui::Color32,
    pub card: egui::Color32,
    pub control: egui::Color32,
    pub control_hover: egui::Color32,
    pub border: egui::Color32,
    pub border_hover: egui::Color32,
    pub accent: egui::Color32,
    pub accent_text: egui::Color32,
    pub text: egui::Color32,
    pub muted: egui::Color32,
    pub subtle: egui::Color32,
    pub warning: egui::Color32,
}

impl UiTheme {
    pub fn from_preset(preset: ThemePreset) -> Self {
        let [background, panel, card, border, accent, text, muted] =
            preset.tokens().map(color_from_rgb);
        let accent_text = if color_luma(accent) > 0.55 {
            egui::Color32::from_rgb(0x0d, 0x0d, 0x0d)
        } else {
            egui::Color32::from_rgb(0xf5, 0xf5, 0xf5)
        };

        Self {
            background,
            sidebar: panel,
            card,
            control: mix_color(card, accent, 0.08),
            control_hover: mix_color(card, accent, 0.16),
            border,
            border_hover: mix_color(border, accent, 0.45),
            accent,
            accent_text,
            text,
            muted,
            subtle: mix_color(muted, background, 0.35),
            warning: egui::Color32::from_rgb(255, 180, 80),
        }
    }

    /// Push the theme into egui's own widget visuals, so stock controls
    /// (buttons, sliders, text fields) match the hand-drawn parts.
    pub fn apply(self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = self.background;
        visuals.panel_fill = self.background;
        visuals.override_text_color = Some(self.text);

        let r6 = egui::Rounding::same(6.0);
        visuals.widgets.noninteractive.rounding = r6;
        visuals.widgets.inactive.rounding = r6;
        visuals.widgets.hovered.rounding = r6;
        visuals.widgets.active.rounding = r6;
        visuals.widgets.open.rounding = r6;

        visuals.widgets.noninteractive.bg_fill = self.background;
        visuals.widgets.inactive.bg_fill = self.control;
        visuals.widgets.hovered.bg_fill = self.control_hover;
        visuals.widgets.active.bg_fill = self.accent;

        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, self.border);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, self.border_hover);
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, self.accent_text);

        visuals.selection.bg_fill = themed_alpha(self.accent, 80);
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, self.accent);

        ctx.set_visuals(visuals);
    }
}

fn color_from_rgb(rgb: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

fn color_luma(color: egui::Color32) -> f32 {
    (0.2126 * color.r() as f32 + 0.7152 * color.g() as f32 + 0.0722 * color.b() as f32) / 255.0
}

pub fn lerp_color(from: egui::Color32, to: egui::Color32, t: f32) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(
        (from.r() as f32 + (to.r() as f32 - from.r() as f32) * t) as u8,
        (from.g() as f32 + (to.g() as f32 - from.g() as f32) * t) as u8,
        (from.b() as f32 + (to.b() as f32 - from.b() as f32) * t) as u8,
        (from.a() as f32 + (to.a() as f32 - from.a() as f32) * t) as u8,
    )
}

pub fn mix_color(from: egui::Color32, to: egui::Color32, t: f32) -> egui::Color32 {
    lerp_color(from, to, t.clamp(0.0, 1.0))
}

pub fn themed_alpha(color: egui::Color32, alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_has_a_name_and_builds() {
        for preset in ThemePreset::ALL {
            assert!(!preset.name().is_empty());
            let theme = UiTheme::from_preset(*preset);
            // Accent text must be one of the two readable extremes.
            assert!(
                theme.accent_text == egui::Color32::from_rgb(0x0d, 0x0d, 0x0d)
                    || theme.accent_text == egui::Color32::from_rgb(0xf5, 0xf5, 0xf5)
            );
        }
    }
}
