//! The recent files list shown in the Files tab, newest first.

use crate::json_file::{load_json, save_json};
use crate::ConfigError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The list never grows beyond this many files.
pub const MAX_RECENT_FILES: usize = 10;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentFiles {
    files: Vec<PathBuf>,
}

impl RecentFiles {
    /// The files, most recently used first.
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Puts a file at the top. If it was already in the list it moves up
    /// instead of appearing twice. The oldest files fall off the end.
    pub fn add(&mut self, path: PathBuf) {
        self.files.retain(|existing| existing != &path);
        self.files.insert(0, path);
        self.files.truncate(MAX_RECENT_FILES);
    }

    /// Removes a file, for example because it no longer exists.
    pub fn remove(&mut self, path: &Path) {
        self.files.retain(|existing| existing != path);
    }

    /// Loads the list from a file. A file that does not exist yet gives an empty list.
    pub fn load(path: &Path) -> Result<RecentFiles, ConfigError> {
        load_json(path)
    }

    /// Saves the list to a file, creating its folder when needed.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        save_json(self, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(recent: &RecentFiles) -> Vec<String> {
        recent
            .files()
            .iter()
            .map(|path| path.display().to_string())
            .collect()
    }

    #[test]
    fn newest_file_comes_first() {
        let mut recent = RecentFiles::default();
        recent.add(PathBuf::from("a.csv"));
        recent.add(PathBuf::from("b.csv"));
        assert_eq!(names(&recent), vec!["b.csv", "a.csv"]);
    }

    #[test]
    fn adding_an_existing_file_moves_it_to_the_top() {
        let mut recent = RecentFiles::default();
        for name in ["a.csv", "b.csv", "c.csv"] {
            recent.add(PathBuf::from(name));
        }
        recent.add(PathBuf::from("a.csv"));
        assert_eq!(names(&recent), vec!["a.csv", "c.csv", "b.csv"]);
    }

    #[test]
    fn the_list_is_capped() {
        let mut recent = RecentFiles::default();
        for number in 0..(MAX_RECENT_FILES + 5) {
            recent.add(PathBuf::from(format!("file{number}.csv")));
        }
        assert_eq!(recent.files().len(), MAX_RECENT_FILES);
        assert_eq!(
            names(&recent)[0],
            format!("file{}.csv", MAX_RECENT_FILES + 4)
        );
    }

    #[test]
    fn remove_takes_a_file_out() {
        let mut recent = RecentFiles::default();
        recent.add(PathBuf::from("a.csv"));
        recent.add(PathBuf::from("b.csv"));
        recent.remove(Path::new("a.csv"));
        assert_eq!(names(&recent), vec!["b.csv"]);
    }

    #[test]
    fn saved_list_loads_back() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("recent_files.json");

        let mut recent = RecentFiles::default();
        recent.add(PathBuf::from("a.csv"));
        recent.save(&path).unwrap();
        assert_eq!(RecentFiles::load(&path), Ok(recent));
    }

    #[test]
    fn a_missing_file_gives_an_empty_list() {
        let folder = tempfile::tempdir().unwrap();
        let recent = RecentFiles::load(&folder.path().join("none.json")).unwrap();
        assert!(recent.files().is_empty());
    }
}
