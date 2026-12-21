//! The stick chart: one vertical stick per distinct value, as tall as its count.

use super::{label, plot_area};
use crate::format::format_number;
use dv_core::charts::FrequencyEntry;
use iced::advanced::text::Alignment;
use iced::widget::canvas::{self, Path, Stroke};
use iced::{mouse, Point, Rectangle, Renderer, Theme};

pub struct StickChart {
    pub entries: Vec<FrequencyEntry>,
}

/// The top of each stick, left to right. Sticks are spread evenly,
/// and the most frequent value reaches the top of the plot.
fn stick_tops(entries: &[FrequencyEntry], plot: Rectangle) -> Vec<Point> {
    let highest = entries
        .iter()
        .map(|entry| entry.count)
        .max()
        .unwrap_or(1)
        .max(1);
    let slot_width = plot.width / entries.len().max(1) as f32;

    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let height = plot.height * entry.count as f32 / highest as f32;
            Point::new(
                plot.x + slot_width * (index as f32 + 0.5),
                plot.y + plot.height - height,
            )
        })
        .collect()
}

impl<Message> canvas::Program<Message> for StickChart {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let palette = theme.palette();
        let text_color = palette.text.scale_alpha(0.75);
        let stick_color = palette.primary.scale_alpha(0.9);

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let plot = plot_area(bounds.size());
        let baseline = plot.y + plot.height;

        for (entry, top) in self.entries.iter().zip(stick_tops(&self.entries, plot)) {
            let foot = Point::new(top.x, baseline);
            let stick = Path::line(foot, top);
            frame.stroke(
                &stick,
                Stroke::default().with_color(stick_color).with_width(3.0),
            );
            frame.fill(&Path::circle(top, 5.0), stick_color);

            let count = entry.count.to_string();
            label(
                &mut frame,
                count,
                Point::new(top.x, top.y - 22.0),
                text_color,
                Alignment::Center,
            );
            let value = format_number(entry.value);
            label(
                &mut frame,
                value,
                Point::new(top.x, baseline + 8.0),
                text_color,
                Alignment::Center,
            );
        }

        let axis = Path::line(
            Point::new(plot.x, baseline),
            Point::new(plot.x + plot.width, baseline),
        );
        frame.stroke(
            &axis,
            Stroke::default().with_color(text_color).with_width(1.0),
        );
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Size;

    fn entry(count: usize) -> FrequencyEntry {
        FrequencyEntry {
            value: 0.0,
            count,
            share: 0.0,
        }
    }

    #[test]
    fn sticks_are_spread_evenly_and_the_most_frequent_reaches_the_top() {
        let plot = Rectangle::new(Point::new(10.0, 20.0), Size::new(300.0, 100.0));
        let tops = stick_tops(&[entry(1), entry(4), entry(2)], plot);

        assert_eq!(tops[0].x, 60.0);
        assert_eq!(tops[1].x, 160.0);
        assert_eq!(tops[2].x, 260.0);
        assert_eq!(tops[1].y, 20.0);
        assert_eq!(tops[0].y, 95.0);
        assert_eq!(tops[2].y, 70.0);
    }
}
