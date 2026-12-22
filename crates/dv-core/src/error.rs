//! Errors that can happen while building a dataset.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum DatasetError {
    /// A value was NaN or infinite. `position` is its index in the dataset.
    NotFinite { position: usize },
}

impl fmt::Display for DatasetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DatasetError::NotFinite { position } => {
                write!(f, "value at position {position} is not a finite number")
            }
        }
    }
}

impl std::error::Error for DatasetError {}

/// Errors that can happen while calculating statistics.
#[derive(Debug, Clone, PartialEq)]
pub enum StatsError {
    /// The dataset has no values, so there is nothing to calculate.
    EmptyDataset,
    /// The geometric mean needs every value to be above 0.
    NonPositiveValue,
    /// The harmonic mean cannot be calculated when a value is 0.
    ContainsZero,
    /// At least 2 values are needed (sample standard deviation, quartiles).
    NotEnoughValues,
    /// No value repeats, so there is no mode.
    NoMode,
    /// Pearson's first coefficient needs exactly one mode.
    NoUniqueMode,
    /// The spread is 0 (all values alike), so the ratio cannot be calculated.
    ZeroSpread,
    /// A histogram needs at least 1 bin.
    ZeroBins,
    /// Two datasets must have the same number of values to be paired up.
    LengthMismatch,
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StatsError::EmptyDataset => write!(f, "the dataset is empty"),
            StatsError::NonPositiveValue => write!(f, "this mean needs all values above 0"),
            StatsError::NotEnoughValues => write!(f, "at least 2 values are needed"),
            StatsError::NoMode => write!(f, "no value repeats, so there is no mode"),
            StatsError::NoUniqueMode => write!(f, "this needs exactly one mode"),
            StatsError::ZeroSpread => write!(f, "the spread is 0, so this cannot be calculated"),
            StatsError::ZeroBins => write!(f, "a histogram needs at least 1 bin"),
            StatsError::LengthMismatch => {
                write!(f, "the two datasets need the same number of values")
            }
            StatsError::ContainsZero => {
                write!(f, "this mean cannot be calculated when a value is 0")
            }
        }
    }
}

impl std::error::Error for StatsError {}
