//! Statistics calculated from a `Dataset`. One file per topic.

mod basic;
mod means;

pub use basic::{arithmetic_mean, bottom_value, median, top_value};
pub use means::{geometric_mean, harmonic_mean, quadratic_mean};
