//! Shared helpers: small config structures stored as JSON files.

use crate::ConfigError;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;
use std::path::Path;

/// Loads a structure from a JSON file. A file that does not exist yet gives the defaults.
pub(crate) fn load_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T, ConfigError> {
    if !path.exists() {
        return Ok(T::default());
    }
    let text = fs::read_to_string(path).map_err(|error| ConfigError::Io(error.to_string()))?;
    serde_json::from_str(&text).map_err(|error| ConfigError::Format(error.to_string()))
}

/// Saves a structure to a JSON file, creating its folder when needed.
pub(crate) fn save_json<T: Serialize>(value: &T, path: &Path) -> Result<(), ConfigError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|error| ConfigError::Io(error.to_string()))?;
    }
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| ConfigError::Format(error.to_string()))?;
    fs::write(path, text).map_err(|error| ConfigError::Io(error.to_string()))
}
