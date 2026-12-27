//! App settings (theme) and the recent files list.
//! Both are small JSON files in the user's config folder.

mod error;
mod json_file;
mod paths;
mod recent_files;
mod settings;

pub use error::ConfigError;
pub use paths::config_dir;
pub use recent_files::{RecentFiles, MAX_RECENT_FILES};
pub use settings::{Settings, ThemeMode};
