//! Errors that can happen while loading or saving config files.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    /// The file could not be read or written.
    Io(String),
    /// The file exists but its content is not valid.
    Format(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(message) => write!(f, "could not access the file: {message}"),
            ConfigError::Format(message) => write!(f, "the file is not valid: {message}"),
        }
    }
}

impl std::error::Error for ConfigError {}
