//! The tabs of the main window.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Data,
    Charts,
    Files,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Data, Tab::Charts, Tab::Files, Tab::Settings];

    pub fn title(self) -> &'static str {
        match self {
            Tab::Data => "Data",
            Tab::Charts => "Charts",
            Tab::Files => "Files",
            Tab::Settings => "Settings",
        }
    }
}
