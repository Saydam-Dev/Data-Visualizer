//! The Charts tab: pick a chart type and see it for the selected dataset.

use crate::charts::{HistogramChart, PieChart, StickChart, MAX_PIE_SLICES};
use crate::theme::glass_card;
use dv_core::charts::{frequency_table, histogram, sturges_bin_count};
use dv_core::Dataset;
use iced::widget::{button, canvas, column, container, row, text};
use iced::{Element, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartKind {
    Histogram,
    Stick,
    Pie,
}

impl ChartKind {
    const ALL: [ChartKind; 3] = [ChartKind::Histogram, ChartKind::Stick, ChartKind::Pie];

    fn title(self) -> &'static str {
        match self {
            ChartKind::Histogram => "Histogram",
            ChartKind::Stick => "Stick chart",
            ChartKind::Pie => "Pie chart",
        }
    }
}

#[derive(Debug, Clone)]
pub enum ChartsMessage {
    KindSelected(ChartKind),
    MoreBins,
    FewerBins,
}

pub struct ChartsTab {
    kind: ChartKind,
    /// How many bins more (or fewer, when negative) than the automatic choice.
    bin_adjustment: i32,
}

impl ChartsTab {
    pub fn new() -> ChartsTab {
        ChartsTab {
            kind: ChartKind::Histogram,
            bin_adjustment: 0,
        }
    }

    pub fn update(&mut self, message: ChartsMessage) {
        match message {
            ChartsMessage::KindSelected(kind) => self.kind = kind,
            ChartsMessage::MoreBins => self.bin_adjustment = (self.bin_adjustment + 1).min(50),
            ChartsMessage::FewerBins => self.bin_adjustment = (self.bin_adjustment - 1).max(-50),
        }
    }

    /// The automatic number of bins plus the user's adjustment, between 1 and 50.
    fn bin_count(&self, value_count: usize) -> usize {
        let automatic = sturges_bin_count(value_count) as i32;
        (automatic + self.bin_adjustment).clamp(1, 50) as usize
    }

    pub fn view(&self, dataset: Option<&Dataset>) -> Element<'_, ChartsMessage> {
        let kinds = row(ChartKind::ALL.iter().map(|&kind| {
            let selected = kind == self.kind;
            button(text(kind.title()))
                .on_press(ChartsMessage::KindSelected(kind))
                .style(move |theme, status| {
                    if selected {
                        button::primary(theme, status)
                    } else {
                        button::secondary(theme, status)
                    }
                })
                .into()
        }))
        .spacing(8);

        let body: Element<'_, ChartsMessage> = match dataset {
            None => text("Pick a dataset in the Data tab first.").into(),
            Some(dataset) => self.chart(dataset),
        };

        let card = column![kinds, body].spacing(16);
        container(card)
            .padding(24)
            .width(Length::Fill)
            .style(glass_card)
            .into()
    }

    fn chart(&self, dataset: &Dataset) -> Element<'_, ChartsMessage> {
        match self.kind {
            ChartKind::Histogram => {
                let bin_count = self.bin_count(dataset.len());
                match histogram(dataset, bin_count) {
                    Err(error) => text(error.to_string()).into(),
                    Ok(histogram) => {
                        let controls = row![
                            text(format!("{} bins", histogram.bins.len())),
                            button("-").on_press(ChartsMessage::FewerBins),
                            button("+").on_press(ChartsMessage::MoreBins),
                        ]
                        .spacing(8);
                        let chart = canvas(HistogramChart {
                            bins: histogram.bins,
                        })
                        .width(Length::Fill)
                        .height(Length::Fixed(360.0));
                        column![controls, chart].spacing(12).into()
                    }
                }
            }
            ChartKind::Stick => match frequency_table(dataset) {
                Err(error) => text(error.to_string()).into(),
                Ok(table) => canvas(StickChart {
                    entries: table.entries,
                })
                .width(Length::Fill)
                .height(Length::Fixed(360.0))
                .into(),
            },
            ChartKind::Pie => match frequency_table(dataset) {
                Err(error) => text(error.to_string()).into(),
                Ok(table) if table.entries.len() > MAX_PIE_SLICES => text(format!(
                    "A pie chart needs {MAX_PIE_SLICES} or fewer different values, \
                     but this dataset has {}. Try the histogram instead.",
                    table.entries.len()
                ))
                .into(),
                Ok(table) => canvas(PieChart {
                    entries: table.entries,
                })
                .width(Length::Fill)
                .height(Length::Fixed(360.0))
                .into(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bin_count_starts_automatic_and_stays_between_1_and_50() {
        let mut tab = ChartsTab::new();
        assert_eq!(tab.bin_count(8), 4);
        tab.update(ChartsMessage::MoreBins);
        assert_eq!(tab.bin_count(8), 5);
        for _ in 0..100 {
            tab.update(ChartsMessage::FewerBins);
        }
        assert_eq!(tab.bin_count(8), 1);
        for _ in 0..200 {
            tab.update(ChartsMessage::MoreBins);
        }
        assert_eq!(tab.bin_count(1000), 50);
    }
}
