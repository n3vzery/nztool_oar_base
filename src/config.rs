//! Persistent settings, saved as JSON.
//!
//! Add a field here, give it a `#[serde(default)]` so old config files keep
//! loading, then bind it to a control in `app.rs`. The app saves the config
//! automatically whenever a value changes.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::theme::ThemePreset;

/// Folder name inside the per-user config directory.
/// Rename this together with `APP_NAME` in `main.rs`.
pub const CONFIG_DIR_NAME: &str = "your-tool";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Example checkbox on the main tab. Replace with your own setting.
    pub example_enabled: bool,
    /// Example slider on the main tab, 0.0 to 100.0.
    pub example_slider: f32,
    /// Example text field on the main tab.
    pub example_text: String,
    /// Example counter behind the main tab button.
    pub example_clicks: u32,
    /// Active color theme, picked on the settings tab.
    pub theme: ThemePreset,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            example_enabled: true,
            example_slider: 50.0,
            example_text: String::new(),
            example_clicks: 0,
            theme: ThemePreset::Default,
        }
    }
}

impl Config {
    /// Load the config from disk. A missing or broken file gives defaults,
    /// so the app always starts.
    pub fn load() -> Self {
        Self::load_from(&config_path())
    }

    pub fn load_from(path: &std::path::Path) -> Self {
        let Ok(json) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut config: Self = serde_json::from_str(&json).unwrap_or_default();
        config.example_slider = config.example_slider.clamp(0.0, 100.0);
        config
    }

    /// Save the config to disk, creating the folder if needed.
    /// Errors are returned for the caller to show or ignore.
    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&config_path())
    }

    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, json)
    }
}

/// Where the config file lives:
/// - Windows: `%APPDATA%\your-tool\config.json`
/// - Linux: `$XDG_CONFIG_HOME/your-tool/config.json`,
///   or `~/.config/your-tool/config.json`
pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

fn config_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join(CONFIG_DIR_NAME);
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(xdg).join(CONFIG_DIR_NAME);
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join(CONFIG_DIR_NAME);
        }
    }
    PathBuf::from(".").join(CONFIG_DIR_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrips_through_json() {
        let config = Config {
            example_enabled: false,
            example_slider: 12.5,
            example_text: "hello".to_owned(),
            example_clicks: 7,
            theme: ThemePreset::Nord,
        };
        let json = serde_json::to_string(&config).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(config, back);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let config: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(config, Config::default());
    }

    #[test]
    fn save_and_load_from_a_path() {
        let dir = std::env::temp_dir().join(format!("nztool_oar_base_test_{}", std::process::id()));
        let path = dir.join("config.json");
        let config = Config {
            example_clicks: 42,
            ..Config::default()
        };
        config.save_to(&path).unwrap();
        assert_eq!(Config::load_from(&path), config);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn broken_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!("nztool_oar_base_bad_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(Config::load_from(&path), Config::default());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
