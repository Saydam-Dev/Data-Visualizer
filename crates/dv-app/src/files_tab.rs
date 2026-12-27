//! The Files tab: open a data file, and reopen recent ones.

use crate::theme::glass_card;
use dv_config::{config_dir, RecentFiles};
use iced::widget::{button, checkbox, column, container, text};
use iced::{Element, Length};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum FilesMessage {
    OpenPressed,
    FileChosen(Option<PathBuf>),
    HeaderToggled(bool),
    RecentPressed(PathBuf),
}

/// What the app should do after the Files tab handled a message.
pub enum Action {
    Nothing,
    /// Show the operating system's "open file" window.
    PickFile,
    /// Import this file.
    Open(PathBuf),
}

pub struct FilesTab {
    recent: RecentFiles,
    recent_path: Option<PathBuf>,
    has_header: bool,
    error: Option<String>,
}

impl FilesTab {
    pub fn new() -> FilesTab {
        let recent_path = config_dir().map(|folder| folder.join("recent_files.json"));
        let recent = recent_path
            .as_deref()
            .and_then(|path| RecentFiles::load(path).ok())
            .unwrap_or_default();
        FilesTab {
            recent,
            recent_path,
            has_header: true,
            error: None,
        }
    }

    /// Whether the first row of a CSV or XLSX file holds the dataset names.
    pub fn has_header(&self) -> bool {
        self.has_header
    }

    pub fn update(&mut self, message: FilesMessage) -> Action {
        match message {
            FilesMessage::OpenPressed => Action::PickFile,
            FilesMessage::FileChosen(Some(path)) | FilesMessage::RecentPressed(path) => {
                Action::Open(path)
            }
            FilesMessage::FileChosen(None) => Action::Nothing,
            FilesMessage::HeaderToggled(has_header) => {
                self.has_header = has_header;
                Action::Nothing
            }
        }
    }

    /// Called by the app after a file was imported successfully.
    pub fn file_opened(&mut self, path: PathBuf) {
        self.error = None;
        self.recent.add(path);
        if let Some(recent_path) = &self.recent_path {
            if let Err(error) = self.recent.save(recent_path) {
                self.error = Some(error.to_string());
            }
        }
    }

    /// Called by the app when a file could not be imported.
    pub fn open_failed(&mut self, message: String) {
        self.error = Some(message);
    }

    pub fn view(&self) -> Element<'_, FilesMessage> {
        let open_card = column![
            text("Open a data file").size(22),
            text("CSV, JSON and XLSX files are supported."),
            checkbox(self.has_header)
                .label("First row has names")
                .on_toggle(FilesMessage::HeaderToggled),
            button("Open file...").on_press(FilesMessage::OpenPressed),
        ]
        .spacing(12);

        let mut recent_card = column![text("Recent files").size(22)].spacing(8);
        if self.recent.files().is_empty() {
            recent_card = recent_card.push(text("None yet."));
        }
        for path in self.recent.files() {
            let name = path.file_name().map_or_else(
                || path.display().to_string(),
                |name| name.to_string_lossy().to_string(),
            );
            recent_card = recent_card.push(
                button(text(name))
                    .on_press(FilesMessage::RecentPressed(path.clone()))
                    .style(button::secondary),
            );
        }

        let mut page = column![card(open_card), card(recent_card)].spacing(20);
        if let Some(error) = &self.error {
            page = page.push(text(error.clone()).style(text::danger));
        }
        page.into()
    }
}

fn card<'a>(content: impl Into<Element<'a, FilesMessage>>) -> Element<'a, FilesMessage> {
    container(content)
        .padding(24)
        .width(Length::Fill)
        .style(glass_card)
        .into()
}

/// Shows the operating system's "open file" window. `None` means the user cancelled.
pub async fn pick_file() -> Option<PathBuf> {
    rfd::AsyncFileDialog::new()
        .add_filter("Data files", &["csv", "json", "xlsx"])
        .pick_file()
        .await
        .map(|handle| handle.path().to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_button_asks_for_the_file_window() {
        let mut tab = FilesTab::new();
        assert!(matches!(
            tab.update(FilesMessage::OpenPressed),
            Action::PickFile
        ));
    }

    #[test]
    fn a_chosen_or_recent_file_is_opened_and_cancelling_does_nothing() {
        let mut tab = FilesTab::new();
        let path = PathBuf::from("data.csv");
        assert!(matches!(
            tab.update(FilesMessage::FileChosen(Some(path.clone()))),
            Action::Open(_)
        ));
        assert!(matches!(
            tab.update(FilesMessage::RecentPressed(path)),
            Action::Open(_)
        ));
        assert!(matches!(
            tab.update(FilesMessage::FileChosen(None)),
            Action::Nothing
        ));
    }

    #[test]
    fn the_header_checkbox_is_remembered() {
        let mut tab = FilesTab::new();
        assert!(tab.has_header());
        tab.update(FilesMessage::HeaderToggled(false));
        assert!(!tab.has_header());
    }
}
