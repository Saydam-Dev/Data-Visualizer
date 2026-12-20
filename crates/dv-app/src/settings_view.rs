//! The Settings tab.

use crate::app::Message;
use crate::theme::glass_card;
use dv_config::ThemeMode;
use iced::widget::{column, container, radio, text};
use iced::{Element, Length};

pub fn view(selected: ThemeMode) -> Element<'static, Message> {
    let option = |label: &'static str, mode: ThemeMode| {
        radio(label, mode, Some(selected), Message::ThemeSelected)
    };

    let card = column![
        text("Appearance").size(22),
        option("Light", ThemeMode::Light),
        option("Dark", ThemeMode::Dark),
        option("Follow the system", ThemeMode::System),
    ]
    .spacing(12);

    container(card)
        .padding(24)
        .width(Length::Fill)
        .style(glass_card)
        .into()
}
