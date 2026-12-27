//! The Data tab: type in numbers to create a dataset, pick one, see its summary.

use crate::summary_view;
use crate::theme::glass_card;
use dv_core::stats::summarize;
use dv_core::Dataset;
use dv_data::dataset_from_text;
use iced::widget::{button, column, container, scrollable, text, text_input};
use iced::{Element, Length};

#[derive(Debug, Clone)]
pub enum DataMessage {
    NameChanged(String),
    NumbersChanged(String),
    AddPressed,
    Selected(usize),
}

#[derive(Default)]
pub struct DataTab {
    datasets: Vec<Dataset>,
    selected: Option<usize>,
    name_input: String,
    numbers_input: String,
    error: Option<String>,
}

impl DataTab {
    /// Adds datasets that came from somewhere else (for example an imported file).
    pub fn add_datasets(&mut self, datasets: Vec<Dataset>) {
        self.datasets.extend(datasets);
        self.selected = self.datasets.len().checked_sub(1);
    }

    /// The dataset picked in the list, if any.
    pub fn selected_dataset(&self) -> Option<&Dataset> {
        self.selected.and_then(|index| self.datasets.get(index))
    }

    pub fn update(&mut self, message: DataMessage) {
        match message {
            DataMessage::NameChanged(name) => self.name_input = name,
            DataMessage::NumbersChanged(numbers) => self.numbers_input = numbers,
            DataMessage::Selected(index) => self.selected = Some(index),
            DataMessage::AddPressed => self.add_typed_dataset(),
        }
    }

    fn add_typed_dataset(&mut self) {
        let name = match self.name_input.trim() {
            "" => format!("Dataset {}", self.datasets.len() + 1),
            typed => typed.to_string(),
        };
        match dataset_from_text(&name, &self.numbers_input) {
            Ok(dataset) => {
                self.add_datasets(vec![dataset]);
                self.name_input.clear();
                self.numbers_input.clear();
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    pub fn view(&self) -> Element<'_, DataMessage> {
        let mut left = column![self.input_card(), self.list_card()].spacing(20);
        if let Some(error) = &self.error {
            left = left.push(text(error.clone()).style(text::danger));
        }

        let right: Element<'_, DataMessage> = match self.selected.and_then(|i| self.datasets.get(i))
        {
            Some(dataset) => {
                scrollable(summary_view::view(dataset.name(), &summarize(dataset))).into()
            }
            None => text("Add a dataset to see its summary.").into(),
        };

        iced::widget::row![
            left.width(Length::FillPortion(2)),
            container(right).width(Length::FillPortion(3))
        ]
        .spacing(20)
        .into()
    }

    fn input_card(&self) -> Element<'_, DataMessage> {
        let card = column![
            text("New dataset").size(22),
            text_input("Name (optional)", &self.name_input).on_input(DataMessage::NameChanged),
            text_input("Numbers, e.g. 4, 8.5, 15 16", &self.numbers_input)
                .on_input(DataMessage::NumbersChanged)
                .on_submit(DataMessage::AddPressed),
            button("Add dataset").on_press(DataMessage::AddPressed),
        ]
        .spacing(12);
        container(card)
            .padding(24)
            .width(Length::Fill)
            .style(glass_card)
            .into()
    }

    fn list_card(&self) -> Element<'_, DataMessage> {
        let mut card = column![text("Datasets").size(22)].spacing(8);
        if self.datasets.is_empty() {
            card = card.push(text("None yet."));
        }
        for (index, dataset) in self.datasets.iter().enumerate() {
            let label = format!("{} ({} values)", dataset.name(), dataset.len());
            let selected = self.selected == Some(index);
            card = card.push(
                button(text(label))
                    .on_press(DataMessage::Selected(index))
                    .style(move |theme, status| {
                        if selected {
                            button::primary(theme, status)
                        } else {
                            button::secondary(theme, status)
                        }
                    }),
            );
        }
        container(card)
            .padding(24)
            .width(Length::Fill)
            .style(glass_card)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_into(tab: &mut DataTab, name: &str, numbers: &str) {
        tab.update(DataMessage::NameChanged(name.to_string()));
        tab.update(DataMessage::NumbersChanged(numbers.to_string()));
        tab.update(DataMessage::AddPressed);
    }

    #[test]
    fn adding_a_dataset_selects_it_and_clears_the_inputs() {
        let mut tab = DataTab::default();
        type_into(&mut tab, "heights", "170 180");
        assert_eq!(tab.datasets.len(), 1);
        assert_eq!(tab.datasets[0].name(), "heights");
        assert_eq!(tab.selected, Some(0));
        assert!(tab.numbers_input.is_empty() && tab.error.is_none());
    }

    #[test]
    fn an_empty_name_gets_a_default() {
        let mut tab = DataTab::default();
        type_into(&mut tab, "  ", "1 2");
        assert_eq!(tab.datasets[0].name(), "Dataset 1");
    }

    #[test]
    fn bad_input_shows_an_error_and_keeps_what_was_typed() {
        let mut tab = DataTab::default();
        type_into(&mut tab, "x", "1 two");
        assert!(tab.datasets.is_empty());
        assert!(tab.error.is_some());
        assert_eq!(tab.numbers_input, "1 two");
    }
}
