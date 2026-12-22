//! The app: its state, the messages it reacts to, and the main window layout.

use crate::charts_tab::{ChartsMessage, ChartsTab};
use crate::data_tab::{DataMessage, DataTab};
use crate::files_tab::{self, Action, FilesMessage, FilesTab};
use crate::tabs::Tab;
use crate::{settings_view, theme};
use dv_config::{config_dir, Settings, ThemeMode};
use dv_data::import_file;
use iced::theme::Mode;
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length, Subscription, Task, Theme};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(Tab),
    Data(DataMessage),
    Charts(ChartsMessage),
    Files(FilesMessage),
    ThemeSelected(ThemeMode),
    SystemThemeChanged(Mode),
}

pub struct App {
    tab: Tab,
    data: DataTab,
    charts: ChartsTab,
    files: FilesTab,
    settings: Settings,
    settings_path: Option<PathBuf>,
    system_mode: Mode,
    theme: Theme,
    /// The last problem to show the user (for example, settings that could not be saved).
    notice: Option<String>,
}

impl App {
    pub fn new() -> (App, Task<Message>) {
        let settings_path = config_dir().map(|folder| folder.join("settings.json"));
        let (settings, notice) = match settings_path.as_deref().map(Settings::load) {
            Some(Ok(settings)) => (settings, None),
            Some(Err(error)) => (Settings::default(), Some(error.to_string())),
            None => (Settings::default(), None),
        };

        let system_mode = Mode::default();
        let app = App {
            tab: Tab::Data,
            data: DataTab::default(),
            charts: ChartsTab::new(),
            files: FilesTab::new(),
            theme: theme::resolve(settings.theme, system_mode),
            settings,
            settings_path,
            system_mode,
            notice,
        };
        // Ask the operating system whether it is currently light or dark.
        (app, iced::system::theme().map(Message::SystemThemeChanged))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let mut task = Task::none();
        match message {
            Message::TabSelected(tab) => self.tab = tab,
            Message::Data(message) => self.data.update(message),
            Message::Charts(message) => self.charts.update(message),
            Message::Files(message) => match self.files.update(message) {
                Action::Nothing => {}
                Action::PickFile => {
                    task = Task::perform(files_tab::pick_file(), |path| {
                        Message::Files(FilesMessage::FileChosen(path))
                    });
                }
                Action::Open(path) => self.open_file(path),
            },
            Message::ThemeSelected(mode) => {
                self.settings.theme = mode;
                self.save_settings();
            }
            Message::SystemThemeChanged(mode) => self.system_mode = mode,
        }
        self.theme = theme::resolve(self.settings.theme, self.system_mode);
        task
    }

    /// Imports a file; on success its datasets appear in the Data tab.
    fn open_file(&mut self, path: PathBuf) {
        match import_file(&path, self.files.has_header()) {
            Ok(datasets) => {
                self.data.add_datasets(datasets);
                self.files.file_opened(path);
                self.tab = Tab::Data;
            }
            Err(error) => self
                .files
                .open_failed(format!("{}: {error}", path.display())),
        }
    }

    fn save_settings(&mut self) {
        if let Some(path) = &self.settings_path {
            if let Err(error) = self.settings.save(path) {
                self.notice = Some(error.to_string());
            }
        }
    }

    pub fn theme(&self) -> Theme {
        self.theme.clone()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        iced::system::theme_changes().map(Message::SystemThemeChanged)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let page = match self.tab {
            Tab::Data => self.data.view().map(Message::Data),
            Tab::Charts => self
                .charts
                .view(self.data.selected_dataset())
                .map(Message::Charts),
            Tab::Files => self.files.view().map(Message::Files),
            Tab::Settings => settings_view::view(self.settings.theme),
        };

        let mut content = column![self.tab_bar(), page].spacing(20);
        if let Some(notice) = &self.notice {
            content = content.push(text(notice.clone()).style(text::danger));
        }

        container(content.padding(24))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::page)
            .into()
    }

    fn tab_bar(&self) -> Element<'_, Message> {
        let tabs = Tab::ALL.iter().map(|&tab| {
            let selected = tab == self.tab;
            button(text(tab.title()))
                .on_press(Message::TabSelected(tab))
                .style(move |theme, status| {
                    if selected {
                        button::primary(theme, status)
                    } else {
                        button::text(theme, status)
                    }
                })
                .into()
        });
        row(tabs).spacing(8).into()
    }
}
