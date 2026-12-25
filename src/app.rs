//! The app shell: custom title bar, sidebar dock and the tab pages.
//!
//! To add a tab: add a variant to `Tab`, an entry in the `tabs` list in
//! `render_sidebar`, and a `render_<name>_tab` function called from
//! `update`. To add a feature: put its settings in `config.rs`, its
//! controls in a card on a tab, and its logic in its own module.

use eframe::egui;
use std::time::{Duration, Instant};

use crate::config::{config_path, Config};
use crate::icons::{paint_icon, Icon};
use crate::theme::{themed_alpha, ThemePreset, UiTheme};
use crate::widgets::{card, row, toggle_ui, CARD_RADIUS, PANEL_INSET};
use crate::APP_NAME;

const SIDEBAR_WIDTH: f32 = 70.0;
const TITLE_BAR_HEIGHT: f32 = 32.0;
const TITLE_BAR_BTN_WIDTH: f32 = 46.0;
/// Left inset of the title pill in the bar, clear of the window edge.
const TITLE_TEXT_INSET: f32 = 14.0;
const TITLE_PILL_PAD_X: f32 = 9.0;
const TITLE_PILL_PAD_Y: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Main,
    Settings,
}

pub struct App {
    config: Config,
    active_tab: Tab,
    applied_theme: Option<ThemePreset>,
    last_saved: Config,
    save_due: Option<Instant>,
}

impl App {
    pub fn new() -> Self {
        let config = Config::load();
        Self {
            last_saved: config.clone(),
            config,
            active_tab: Tab::Main,
            applied_theme: None,
            save_due: None,
        }
    }

    /// Save shortly after the last change, so dragging a slider or typing
    /// does not rewrite the file on every frame.
    fn autosave(&mut self, ctx: &egui::Context) {
        if self.config != self.last_saved {
            if self.save_due.is_none() {
                self.save_due = Some(Instant::now() + Duration::from_millis(400));
            }
            ctx.request_repaint_after(Duration::from_millis(450));
        }
        if let Some(due) = self.save_due {
            if Instant::now() >= due {
                if self.config.save().is_ok() {
                    self.last_saved = self.config.clone();
                }
                self.save_due = None;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let theme = UiTheme::from_preset(self.config.theme);
        if self.applied_theme != Some(self.config.theme) {
            theme.apply(ctx);
            self.applied_theme = Some(self.config.theme);
        }

        render_title_bar(ctx, theme);
        if let Some(tab) = render_sidebar(ctx, theme, self.active_tab) {
            self.active_tab = tab;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme.background))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(PANEL_INSET);
                        ui.horizontal(|ui| {
                            ui.add_space(PANEL_INSET);
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width() - PANEL_INSET);
                                match self.active_tab {
                                    Tab::Main => self.render_main_tab(ui, theme),
                                    Tab::Settings => self.render_settings_tab(ui, theme),
                                }
                            });
                        });
                    });
            });

        self.autosave(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.config != self.last_saved {
            let _ = self.config.save();
        }
    }
}

impl App {
    fn render_main_tab(&mut self, ui: &mut egui::Ui, theme: UiTheme) {
        card(ui, theme, "Example controls", |ui| {
            row(ui, theme, "Checkbox", |ui| {
                ui.checkbox(&mut self.config.example_enabled, "Enabled");
            });
            ui.add_space(6.0);
            row(ui, theme, "Toggle", |ui| {
                toggle_ui(ui, theme, &mut self.config.example_enabled);
                ui.label(
                    egui::RichText::new("Same value as the checkbox")
                        .color(theme.subtle)
                        .size(11.5),
                );
            });
            ui.add_space(6.0);
            row(ui, theme, "Slider", |ui| {
                ui.add(egui::Slider::new(
                    &mut self.config.example_slider,
                    0.0..=100.0,
                ));
            });
            ui.add_space(6.0);
            row(ui, theme, "Text field", |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.config.example_text)
                        .hint_text("Type something")
                        .desired_width(220.0),
                );
            });
            ui.add_space(6.0);
            row(ui, theme, "Button", |ui| {
                if ui.button("Click me").clicked() {
                    self.config.example_clicks = self.config.example_clicks.saturating_add(1);
                }
                ui.label(
                    egui::RichText::new(format!("Clicked {} times", self.config.example_clicks))
                        .color(theme.muted)
                        .size(12.5),
                );
            });
        });

        card(ui, theme, "Your feature here", |ui| {
            ui.label(
                egui::RichText::new(
                    "This card is a placeholder. Replace it with your own controls, \
                     or delete it and add a new tab.",
                )
                .color(theme.muted)
                .size(12.5),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(format!(
                    "enabled: {}   slider: {:.0}   text: {:?}",
                    self.config.example_enabled,
                    self.config.example_slider,
                    self.config.example_text
                ))
                .color(theme.subtle)
                .size(11.5)
                .monospace(),
            );
        });
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui, theme: UiTheme) {
        card(ui, theme, "Appearance", |ui| {
            row(ui, theme, "Theme", |ui| {
                egui::ComboBox::from_id_salt("theme_preset")
                    .selected_text(self.config.theme.name())
                    .show_ui(ui, |ui| {
                        for preset in ThemePreset::ALL {
                            ui.selectable_value(&mut self.config.theme, *preset, preset.name());
                        }
                    });
            });
        });

        card(ui, theme, "Config", |ui| {
            ui.label(
                egui::RichText::new(
                    "Settings save automatically a moment after you change them, \
                     and load again on the next start.",
                )
                .color(theme.muted)
                .size(12.5),
            );
            ui.add_space(8.0);
            row(ui, theme, "File", |ui| {
                ui.label(
                    egui::RichText::new(config_path().display().to_string())
                        .color(theme.subtle)
                        .size(11.5)
                        .monospace(),
                );
            });
            ui.add_space(6.0);
            row(ui, theme, "Values", |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "enabled: {}   slider: {:.0}   clicks: {}",
                        self.config.example_enabled,
                        self.config.example_slider,
                        self.config.example_clicks
                    ))
                    .color(theme.subtle)
                    .size(11.5)
                    .monospace(),
                );
            });
            ui.add_space(10.0);
            if ui
                .button(egui::RichText::new("Reset to defaults").color(theme.warning))
                .clicked()
            {
                self.config = Config::default();
            }
        });
    }
}

/// Custom title bar: the window has no OS decorations, so the bar paints
/// the title on a pill, drags the window, and carries the window buttons.
fn render_title_bar(ctx: &egui::Context, theme: UiTheme) {
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let close_hover = egui::Color32::from_rgb(232, 17, 35);

    egui::TopBottomPanel::top("custom_title_bar")
        .exact_height(TITLE_BAR_HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::none().fill(theme.sidebar))
        .show(ctx, |ui| {
            let bar_rect = ui.max_rect();
            ui.painter().hline(
                bar_rect.x_range(),
                bar_rect.bottom(),
                egui::Stroke::new(1.0_f32, theme.border),
            );

            // Drag handle: the whole bar except the window buttons.
            let drag_rect = egui::Rect::from_min_max(
                bar_rect.min,
                egui::pos2(
                    bar_rect.right() - TITLE_BAR_BTN_WIDTH * 3.0,
                    bar_rect.bottom(),
                ),
            );
            let drag = ui.interact(
                drag_rect,
                ui.id().with("title_bar_drag"),
                egui::Sense::click_and_drag(),
            );
            if drag.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }

            // Title on a fully rounded pill.
            let font = egui::FontId::proportional(12.5);
            let galley = ui
                .painter()
                .layout_no_wrap(APP_NAME.to_owned(), font, theme.text);
            let pill = egui::Rect::from_min_size(
                egui::pos2(
                    bar_rect.left() + TITLE_TEXT_INSET,
                    bar_rect.center().y - (galley.size().y / 2.0 + TITLE_PILL_PAD_Y),
                ),
                egui::vec2(
                    galley.size().x + TITLE_PILL_PAD_X * 2.0,
                    galley.size().y + TITLE_PILL_PAD_Y * 2.0,
                ),
            );
            let painter = ui.painter().with_clip_rect(drag_rect);
            painter.rect(
                pill,
                pill.height() / 2.0,
                theme.card,
                egui::Stroke::new(1.0_f32, theme.border),
            );
            painter.galley(
                egui::pos2(
                    pill.left() + TITLE_PILL_PAD_X,
                    bar_rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                theme.text,
            );

            // Window buttons on the right edge: close, maximize, minimize.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;

                if title_bar_button(
                    ui,
                    theme,
                    TitleButtonIcon::Close,
                    close_hover,
                    egui::Color32::WHITE,
                )
                .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }

                let max_icon = if maximized {
                    TitleButtonIcon::Restore
                } else {
                    TitleButtonIcon::Maximize
                };
                if title_bar_button(ui, theme, max_icon, theme.control_hover, theme.text).clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }

                if title_bar_button(
                    ui,
                    theme,
                    TitleButtonIcon::Minimize,
                    theme.control_hover,
                    theme.text,
                )
                .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
            });
        });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TitleButtonIcon {
    Minimize,
    Maximize,
    Restore,
    Close,
}

fn title_bar_button(
    ui: &mut egui::Ui,
    theme: UiTheme,
    icon: TitleButtonIcon,
    hover_fill: egui::Color32,
    hover_text: egui::Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(TITLE_BAR_BTN_WIDTH, TITLE_BAR_HEIGHT),
        egui::Sense::click(),
    );

    if ui.is_rect_visible(rect) {
        let hover_t = ui
            .ctx()
            .animate_bool_with_time(response.id, response.hovered(), 0.1);
        if hover_t > 0.0 {
            ui.painter()
                .rect_filled(rect, 0.0, themed_alpha(hover_fill, (220.0 * hover_t) as u8));
        }
        let icon_color = if response.hovered() {
            hover_text
        } else {
            theme.muted
        };
        let c = rect.center();
        let stroke = egui::Stroke::new(1.0_f32, icon_color);
        let s = 5.0; // All icons have matching 10px dimensions.

        match icon {
            TitleButtonIcon::Minimize => {
                ui.painter()
                    .line_segment([egui::pos2(c.x - s, c.y), egui::pos2(c.x + s, c.y)], stroke);
            }
            TitleButtonIcon::Maximize => {
                let r = egui::Rect::from_center_size(c, egui::vec2(s * 2.0, s * 2.0));
                ui.painter().rect_stroke(r, 0.0, stroke);
            }
            TitleButtonIcon::Restore => {
                let front = egui::Rect::from_min_max(
                    egui::pos2(c.x - s, c.y - 2.0),
                    egui::pos2(c.x + 2.0, c.y + s),
                );
                ui.painter().rect_stroke(front, 0.0, stroke);
                ui.painter().line_segment(
                    [egui::pos2(c.x - 2.0, c.y - s), egui::pos2(c.x + s, c.y - s)],
                    stroke,
                );
                ui.painter().line_segment(
                    [egui::pos2(c.x + s, c.y - s), egui::pos2(c.x + s, c.y + 2.0)],
                    stroke,
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(c.x - 2.0, c.y - s),
                        egui::pos2(c.x - 2.0, c.y - 2.0),
                    ],
                    stroke,
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(c.x + 2.0, c.y + 2.0),
                        egui::pos2(c.x + s, c.y + 2.0),
                    ],
                    stroke,
                );
            }
            TitleButtonIcon::Close => {
                let close_stroke = egui::Stroke::new(1.2_f32, icon_color);
                ui.painter().line_segment(
                    [egui::pos2(c.x - s, c.y - s), egui::pos2(c.x + s, c.y + s)],
                    close_stroke,
                );
                ui.painter().line_segment(
                    [egui::pos2(c.x - s, c.y + s), egui::pos2(c.x + s, c.y - s)],
                    close_stroke,
                );
            }
        }
    }

    response
}

/// Left icon dock. It is a card like the section cards, inset from the
/// window edges by the same margin. Returns the tab that was clicked.
fn render_sidebar(ctx: &egui::Context, theme: UiTheme, active_tab: Tab) -> Option<Tab> {
    let mut clicked_tab = None;

    egui::SidePanel::left("sidebar")
        .exact_width(SIDEBAR_WIDTH)
        .resizable(false)
        .frame(egui::Frame::none().fill(theme.background))
        .show_separator_line(false)
        .show(ctx, |ui| {
            let card_rect = ui.max_rect().shrink(PANEL_INSET);
            ui.painter().rect(
                card_rect,
                CARD_RADIUS,
                theme.card,
                egui::Stroke::new(1.0_f32, theme.border),
            );

            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(card_rect), |ui| {
                ui.add_space(20.0);

                // Nav icons: (icon, tab, tooltip)
                let tabs: &[(Icon, Tab, &str)] = &[
                    (Icon::Home, Tab::Main, "Main"),
                    (Icon::Settings, Tab::Settings, "Settings"),
                ];

                for (i, (icon, tab, label)) in tabs.iter().enumerate() {
                    let is_active = active_tab == *tab;
                    let icon_color = if is_active { theme.accent } else { theme.muted };

                    ui.add_space(8.0);

                    let (row_rect, row_response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 44.0),
                        egui::Sense::click(),
                    );
                    let row_response = row_response.on_hover_text(*label);
                    if row_response.clicked() {
                        clicked_tab = Some(*tab);
                    }

                    let button_rect =
                        egui::Rect::from_center_size(row_rect.center(), egui::vec2(52.0, 40.0));

                    let hover_t = ui.ctx().animate_bool_with_time(
                        row_response.id,
                        row_response.hovered(),
                        0.12,
                    );
                    let active_t = ui.ctx().animate_bool_with_time(
                        ui.make_persistent_id(format!("tab_active_{}", i)),
                        is_active,
                        0.12,
                    );

                    if active_t > 0.0 {
                        ui.painter().rect_filled(
                            button_rect,
                            10.0,
                            themed_alpha(theme.accent, (20.0 * active_t) as u8),
                        );
                        ui.painter().rect_stroke(
                            button_rect,
                            10.0,
                            egui::Stroke::new(
                                1.0_f32,
                                themed_alpha(theme.accent, (40.0 * active_t) as u8),
                            ),
                        );
                    } else if hover_t > 0.0 {
                        ui.painter().rect_filled(
                            button_rect,
                            10.0,
                            themed_alpha(theme.text, (10.0 * hover_t) as u8),
                        );
                    }

                    let icon_rect =
                        egui::Rect::from_center_size(row_rect.center(), egui::vec2(22.0, 22.0));
                    paint_icon(
                        ui.painter(),
                        *icon,
                        icon_rect,
                        icon_color,
                        if is_active { 2.0 } else { 1.7 },
                    );
                }

                // Bottom: version, inside the dock card.
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .color(theme.subtle)
                            .size(10.0),
                    );
                });
            });
        });

    clicked_tab
}
