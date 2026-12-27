//! Drawing the charts on an iced canvas. The numbers come from `dv_core::charts`.

mod histogram;
mod pie;
mod stick;

pub use histogram::HistogramChart;
pub use pie::{PieChart, MAX_PIE_SLICES};
pub use stick::StickChart;

use iced::advanced::text::Alignment;
use iced::widget::canvas;
use iced::{Color, Point, Rectangle, Size};

/// Draws a small piece of text on a chart.
fn label(
    frame: &mut canvas::Frame,
    content: String,
    position: Point,
    color: Color,
    align: Alignment,
) {
    frame.fill_text(canvas::Text {
        content,
        position,
        color,
        size: 12.0.into(),
        align_x: align,
        ..canvas::Text::default()
    });
}

/// The empty margins around the plotting area (room for the labels).
const LEFT: f32 = 48.0;
const TOP: f32 = 20.0;
const RIGHT: f32 = 16.0;
const BOTTOM: f32 = 36.0;

/// The rectangle where the bars or sticks are drawn, inside the margins.
fn plot_area(size: Size) -> Rectangle {
    let width = (size.width - LEFT - RIGHT).max(1.0);
    let height = (size.height - TOP - BOTTOM).max(1.0);
    Rectangle::new(Point::new(LEFT, TOP), Size::new(width, height))
}
