//! The simplest statistics: top value, bottom value, median, arithmetic mean.

use crate::{Dataset, StatsError};

/// Fails early when there is nothing to calculate.
pub(super) fn ensure_not_empty(dataset: &Dataset) -> Result<(), StatsError> {
    if dataset.is_empty() {
        Err(StatsError::EmptyDataset)
    } else {
        Ok(())
    }
}

/// The largest value.
pub fn top_value(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    Ok(dataset
        .values()
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max))
}

/// The smallest value.
pub fn bottom_value(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    Ok(dataset
        .values()
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min))
}

/// The sum of all values divided by how many there are.
pub fn arithmetic_mean(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    let sum: f64 = dataset.values().iter().sum();
    Ok(sum / dataset.len() as f64)
}

/// The middle value; with an even count, the average of the two middle values.
pub fn median(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    Ok(median_of_sorted(&dataset.sorted_values()))
}

/// Median of values that are already sorted. The slice must not be empty.
pub(super) fn median_of_sorted(sorted: &[f64]) -> f64 {
    let middle = sorted.len() / 2;

    if sorted.len() % 2 == 1 {
        sorted[middle]
    } else {
        sorted[middle - 1].midpoint(sorted[middle])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    #[test]
    fn top_and_bottom_value() {
        let data = dataset(vec![3.0, -1.0, 7.5, 2.0]);
        assert_eq!(top_value(&data), Ok(7.5));
        assert_eq!(bottom_value(&data), Ok(-1.0));
    }

    #[test]
    fn arithmetic_mean_of_four_values() {
        assert_eq!(arithmetic_mean(&dataset(vec![1.0, 2.0, 3.0, 4.0])), Ok(2.5));
    }

    #[test]
    fn median_with_odd_count_is_the_middle_value() {
        assert_eq!(median(&dataset(vec![3.0, 1.0, 2.0])), Ok(2.0));
    }

    #[test]
    fn median_with_even_count_averages_the_two_middle_values() {
        assert_eq!(median(&dataset(vec![4.0, 1.0, 3.0, 2.0])), Ok(2.5));
    }

    #[test]
    fn median_of_huge_values_does_not_overflow() {
        assert_eq!(median(&dataset(vec![f64::MAX, f64::MAX])), Ok(f64::MAX));
    }

    #[test]
    fn empty_dataset_is_an_error() {
        let empty = Dataset::new("empty");
        assert_eq!(top_value(&empty), Err(StatsError::EmptyDataset));
        assert_eq!(bottom_value(&empty), Err(StatsError::EmptyDataset));
        assert_eq!(arithmetic_mean(&empty), Err(StatsError::EmptyDataset));
        assert_eq!(median(&empty), Err(StatsError::EmptyDataset));
    }
}
