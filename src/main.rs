//! A stripped MIT base derived from Nztool OAR.
//!
//! Window, theme, sidebar tabs and config persistence, with placeholder
//! controls instead of features. Start in `app.rs` to add your own tab,
//! and in `config.rs` to add your own settings.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod config;
mod icons;
mod theme;
mod widgets;

use eframe::egui;

/// The app name shown in the title bar and the window title.
/// Rename your project here, plus `CONFIG_DIR_NAME` in `config.rs`
/// and the package name in `Cargo.toml`.
pub const APP_NAME: &str = "Your Tool";

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([680.0, 560.0])
            .with_min_inner_size([560.0, 460.0])
            .with_resizable(true)
            .with_decorations(false)
            .with_transparent(false),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(app::App::new()))),
    )
}
