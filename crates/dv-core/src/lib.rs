//! Core of Data-Visualizer: the dataset model and the statistics.

mod dataset;
mod error;
pub mod stats;

pub use dataset::Dataset;
pub use error::{DatasetError, StatsError};
