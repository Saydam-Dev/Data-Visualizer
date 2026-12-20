//! The mode: the value (or values) that appear most often.

use super::basic::ensure_not_empty;
use crate::{Dataset, StatsError};

/// Each distinct value with how many times it appears, smallest value first.
pub(crate) fn value_counts(dataset: &Dataset) -> Vec<(f64, usize)> {
    let mut counts: Vec<(f64, usize)> = Vec::new();
    for value in dataset.sorted_values() {
        match counts.last_mut() {
            Some((last_value, count)) if *last_value == value => *count += 1,
            _ => counts.push((value, 1)),
        }
    }
    counts
}

/// All values that appear most often, smallest first.
/// Fails when no value repeats (every value appears once).
pub fn modes(dataset: &Dataset) -> Result<Vec<f64>, StatsError> {
    ensure_not_empty(dataset)?;

    let counts = value_counts(dataset);
    let highest = counts.iter().map(|&(_, count)| count).max().unwrap_or(0);
    if highest < 2 {
        return Err(StatsError::NoMode);
    }

    Ok(counts
        .into_iter()
        .filter(|&(_, count)| count == highest)
        .map(|(value, _)| value)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    #[test]
    fn single_mode() {
        assert_eq!(modes(&dataset(vec![1.0, 2.0, 2.0, 3.0])), Ok(vec![2.0]));
    }

    #[test]
    fn several_modes_come_back_smallest_first() {
        assert_eq!(
            modes(&dataset(vec![5.0, 1.0, 5.0, 1.0, 3.0])),
            Ok(vec![1.0, 5.0])
        );
    }

    #[test]
    fn no_repeated_value_means_no_mode() {
        assert_eq!(
            modes(&dataset(vec![1.0, 2.0, 3.0])),
            Err(StatsError::NoMode)
        );
    }

    #[test]
    fn empty_dataset_is_an_error() {
        assert_eq!(modes(&Dataset::new("empty")), Err(StatsError::EmptyDataset));
    }
}
