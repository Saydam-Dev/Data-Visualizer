//! Core of Data-Visualizer: the dataset model and the statistics.

pub mod charts;
mod dataset;
mod error;
pub mod stats;

pub use dataset::Dataset;
pub use error::{DatasetError, StatsError};
