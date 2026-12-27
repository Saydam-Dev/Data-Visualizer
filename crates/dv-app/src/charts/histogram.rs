//! The histogram: one bar per bin, as tall as its count.

use super::{label, plot_area};
use crate::format::format_number;
use dv_core::charts::Bin;
use iced::advanced::text::Alignment;
use iced::widget::canvas::{self, Path, Stroke};
use iced::{mouse, Point, Rectangle, Renderer, Size, Theme};

pub struct HistogramChart {
    pub bins: Vec<Bin>,
}

/// One rectangle per bin, left to right. The tallest bin fills the full height.
fn bar_rectangles(bins: &[Bin], plot: Rectangle) -> Vec<Rectangle> {
    let tallest = bins.iter().map(|bin| bin.count).max().unwrap_or(1).max(1);
    let bar_width = plot.width / bins.len().max(1) as f32;

    bins.iter()
        .enumerate()
        .map(|(index, bin)| {
            let height = plot.height * bin.count as f32 / tallest as f32;
            Rectangle::new(
                Point::new(
                    plot.x + bar_width * index as f32,
                    plot.y + plot.height - height,
                ),
                Size::new(bar_width, height),
            )
        })
        .collect()
}

impl<Message> canvas::Program<Message> for HistogramChart {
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
        let bar_color = palette.primary.scale_alpha(0.85);

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let plot = plot_area(bounds.size());
        let baseline = plot.y + plot.height;

        for (bin, bar) in self.bins.iter().zip(bar_rectangles(&self.bins, plot)) {
            // A thin gap between bars keeps them apart.
            let drawn = Rectangle::new(
                Point::new(bar.x + 1.0, bar.y),
                Size::new((bar.width - 2.0).max(1.0), bar.height),
            );
            frame.fill_rectangle(drawn.position(), drawn.size(), bar_color);
            let middle = bar.x + bar.width / 2.0;
            label(
                &mut frame,
                bin.count.to_string(),
                Point::new(middle, bar.y - 16.0),
                text_color,
                Alignment::Center,
            );
            label(
                &mut frame,
                format_number(bin.start),
                Point::new(bar.x, baseline + 8.0),
                text_color,
                Alignment::Center,
            );
        }
        if let Some(last) = self.bins.last() {
            let right_edge = plot.x + plot.width;
            label(
                &mut frame,
                format_number(last.end),
                Point::new(right_edge, baseline + 8.0),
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

    fn bin(count: usize) -> Bin {
        Bin {
            start: 0.0,
            end: 1.0,
            count,
        }
    }

    #[test]
    fn the_tallest_bin_fills_the_height_and_others_are_proportional() {
        let plot = Rectangle::new(Point::new(10.0, 20.0), Size::new(300.0, 100.0));
        let bars = bar_rectangles(&[bin(2), bin(4), bin(0)], plot);

        assert_eq!(bars[1].height, 100.0);
        assert_eq!(bars[0].height, 50.0);
        assert_eq!(bars[2].height, 0.0);
        // Every bar sits on the baseline and bars are placed side by side.
        assert!(bars.iter().all(|bar| bar.y + bar.height == 120.0));
        assert_eq!(bars[0].width, 100.0);
        assert_eq!(bars[1].x, 110.0);
    }

    #[test]
    fn all_zero_counts_do_not_divide_by_zero() {
        let plot = Rectangle::new(Point::new(0.0, 0.0), Size::new(100.0, 100.0));
        let bars = bar_rectangles(&[bin(0), bin(0)], plot);
        assert!(bars.iter().all(|bar| bar.height == 0.0));
    }
}
