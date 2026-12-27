//! User settings, saved as JSON.

use crate::json_file::{load_json, save_json};
use crate::ConfigError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// How the app picks its colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
    /// Follow the operating system (the default).
    #[default]
    System,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)] // a settings file from an older version still loads
pub struct Settings {
    pub theme: ThemeMode,
}

impl Settings {
    /// Loads settings from a file. A file that does not exist yet gives the defaults.
    pub fn load(path: &Path) -> Result<Settings, ConfigError> {
        load_json(path)
    }

    /// Saves settings to a file, creating its folder when needed.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        save_json(self, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_default_theme_follows_the_system() {
        assert_eq!(Settings::default().theme, ThemeMode::System);
    }

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        let settings = Settings::load(&folder.path().join("settings.json")).unwrap();
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn saved_settings_load_back_even_in_a_new_folder() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("deeper").join("settings.json");

        let settings = Settings {
            theme: ThemeMode::Dark,
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), Ok(settings));
    }

    #[test]
    fn an_empty_object_keeps_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        fs::write(&path, "{}").unwrap();
        assert_eq!(Settings::load(&path), Ok(Settings::default()));
    }

    #[test]
    fn a_broken_file_is_reported_not_ignored() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        fs::write(&path, "{ not json").unwrap();
        assert!(matches!(Settings::load(&path), Err(ConfigError::Format(_))));
    }
}
