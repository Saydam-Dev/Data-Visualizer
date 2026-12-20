//! The summary panel: every statistic of the selected dataset as label/value rows.

use crate::theme::glass_card;
use dv_core::stats::Summary;
use dv_core::StatsError;
use iced::widget::{column, container, row, text};
use iced::{Element, Length};

/// Shows a number with up to 4 decimals and no useless trailing zeros.
fn format_number(value: f64) -> String {
    let text = format!("{value:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

/// A number, or the reason it could not be calculated.
fn show(result: &Result<f64, StatsError>) -> String {
    match result {
        Ok(value) => format_number(*value),
        Err(error) => error.to_string(),
    }
}

/// The rows of the panel, in display order.
fn rows(summary: &Summary) -> Vec<(&'static str, String)> {
    let modes = match &summary.modes {
        Ok(values) => values
            .iter()
            .map(|v| format_number(*v))
            .collect::<Vec<_>>()
            .join(", "),
        Err(error) => error.to_string(),
    };
    let quartiles = match &summary.quartiles {
        Ok(q) => format!(
            "{} | {} | {}",
            format_number(q.q1),
            format_number(q.q2),
            format_number(q.q3)
        ),
        Err(error) => error.to_string(),
    };

    vec![
        ("Count", summary.count.to_string()),
        ("Top value", show(&summary.top_value)),
        ("Bottom value", show(&summary.bottom_value)),
        ("Median", show(&summary.median)),
        ("Mode", modes),
        ("Quartiles (Q1 | Q2 | Q3)", quartiles),
        ("Arithmetic mean", show(&summary.arithmetic_mean)),
        ("Geometric mean", show(&summary.geometric_mean)),
        ("Harmonic mean", show(&summary.harmonic_mean)),
        ("Quadratic mean (RMS)", show(&summary.quadratic_mean)),
        (
            "Standard deviation (population)",
            show(&summary.population_standard_deviation),
        ),
        (
            "Standard deviation (sample)",
            show(&summary.sample_standard_deviation),
        ),
        ("Bowley skewness", show(&summary.bowley_skewness)),
        (
            "Pearson skewness (mode)",
            show(&summary.pearson_first_skewness),
        ),
        (
            "Pearson skewness (median)",
            show(&summary.pearson_second_skewness),
        ),
    ]
}

pub fn view<'a, Message: 'a>(name: &str, summary: &Summary) -> Element<'a, Message> {
    let mut panel = column![text(format!("Summary of {name}")).size(22)].spacing(10);
    for (label, value) in rows(summary) {
        panel = panel.push(
            row![
                text(label).width(Length::FillPortion(3)),
                text(value).width(Length::FillPortion(2)),
            ]
            .spacing(12),
        );
    }
    container(panel)
        .padding(24)
        .width(Length::Fill)
        .style(glass_card)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dv_core::stats::summarize;
    use dv_core::Dataset;

    #[test]
    fn numbers_lose_useless_zeros() {
        assert_eq!(format_number(2.0), "2");
        assert_eq!(format_number(2.5), "2.5");
        assert_eq!(format_number(100.0), "100");
        assert_eq!(format_number(0.123456), "0.1235");
        assert_eq!(format_number(-0.00001), "0");
    }

    #[test]
    fn failed_statistics_show_their_reason() {
        let data = Dataset::from_values("test", vec![0.0, 1.0, 2.0]).unwrap();
        let shown = rows(&summarize(&data));
        let geometric = shown
            .iter()
            .find(|(label, _)| *label == "Geometric mean")
            .unwrap();
        assert_eq!(geometric.1, StatsError::NonPositiveValue.to_string());
    }
}
