//! Where the config files live on each operating system.

use std::path::PathBuf;

/// The app's config folder, for example `~/.config/Data-Visualizer` on Linux,
/// `%APPDATA%\Data-Visualizer` on Windows and
/// `~/Library/Application Support/Data-Visualizer` on macOS.
/// Returns `None` when the system gives no config folder.
pub fn config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|folder| folder.join("Data-Visualizer"))
}
