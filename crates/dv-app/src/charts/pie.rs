//! The pie chart: one slice per distinct value, as big as its share.

use super::label;
use crate::format::format_number;
use dv_core::charts::FrequencyEntry;
use iced::advanced::text::Alignment;
use iced::widget::canvas::{self, path::Arc, Path};
use iced::{mouse, Color, Point, Radians, Rectangle, Renderer, Size, Theme};
use std::f32::consts::{FRAC_PI_2, TAU};

/// More slices than this are unreadable, so the Charts tab refuses them.
pub const MAX_PIE_SLICES: usize = 12;

pub struct PieChart {
    pub entries: Vec<FrequencyEntry>,
}

/// Start and end angle of each slice, going clockwise from the top.
fn slice_angles(shares: &[f64]) -> Vec<(f32, f32)> {
    let mut start = -FRAC_PI_2;
    shares
        .iter()
        .map(|&share| {
            let end = start + share as f32 * TAU;
            let angles = (start, end);
            start = end;
            angles
        })
        .collect()
}

/// A soft color for slice number `index` out of `total`, spread around the color wheel.
fn slice_color(index: usize, total: usize) -> Color {
    hsl_to_color(360.0 * index as f32 / total.max(1) as f32, 0.55, 0.62)
}

/// Hue in degrees (0 to 360), saturation and lightness from 0 to 1.
fn hsl_to_color(hue: f32, saturation: f32, lightness: f32) -> Color {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let secondary = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let offset = lightness - chroma / 2.0;
    let (red, green, blue) = match (hue / 60.0) as u32 {
        0 => (chroma, secondary, 0.0),
        1 => (secondary, chroma, 0.0),
        2 => (0.0, chroma, secondary),
        3 => (0.0, secondary, chroma),
        4 => (secondary, 0.0, chroma),
        _ => (chroma, 0.0, secondary),
    };
    Color::from_rgb(red + offset, green + offset, blue + offset)
}

impl<Message> canvas::Program<Message> for PieChart {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let text_color = theme.palette().text.scale_alpha(0.85);
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let radius = (bounds.height.min(bounds.width * 0.55) / 2.0 - 8.0).max(10.0);
        let center = Point::new(radius + 16.0, bounds.height / 2.0);
        let shares: Vec<f64> = self.entries.iter().map(|entry| entry.share).collect();
        let total = self.entries.len();

        for (index, (start, end)) in slice_angles(&shares).into_iter().enumerate() {
            let slice = Path::new(|builder| {
                builder.move_to(center);
                builder.arc(Arc {
                    center,
                    radius,
                    start_angle: Radians(start),
                    end_angle: Radians(end),
                });
                builder.close();
            });
            frame.fill(&slice, slice_color(index, total));
        }

        // Legend on the right: a color swatch, the value and its percentage.
        let legend_x = center.x + radius + 32.0;
        let legend_top = (bounds.height - total as f32 * 22.0) / 2.0;
        for (index, entry) in self.entries.iter().enumerate() {
            let y = legend_top + index as f32 * 22.0;
            frame.fill_rectangle(
                Point::new(legend_x, y),
                Size::new(12.0, 12.0),
                slice_color(index, total),
            );
            let text = format!(
                "{}  ({:.1}%)",
                format_number(entry.value),
                entry.share * 100.0
            );
            label(
                &mut frame,
                text,
                Point::new(legend_x + 20.0, y - 1.0),
                text_color,
                Alignment::Left,
            );
        }
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_start_at_the_top_and_go_all_the_way_round() {
        let angles = slice_angles(&[0.5, 0.25, 0.25]);
        assert_eq!(angles[0].0, -FRAC_PI_2);
        assert!((angles[0].1 - FRAC_PI_2).abs() < 1e-5);
        assert_eq!(angles[1].0, angles[0].1);
        assert!((angles[2].1 - (TAU - FRAC_PI_2)).abs() < 1e-5);
    }

    #[test]
    fn hsl_colors_match_known_values() {
        assert_eq!(hsl_to_color(0.0, 1.0, 0.5), Color::from_rgb(1.0, 0.0, 0.0));
        assert_eq!(
            hsl_to_color(120.0, 1.0, 0.5),
            Color::from_rgb(0.0, 1.0, 0.0)
        );
        assert_eq!(
            hsl_to_color(240.0, 1.0, 0.5),
            Color::from_rgb(0.0, 0.0, 1.0)
        );
    }

    #[test]
    fn neighbouring_slices_get_different_colors() {
        assert_ne!(slice_color(0, 5), slice_color(1, 5));
    }
}
