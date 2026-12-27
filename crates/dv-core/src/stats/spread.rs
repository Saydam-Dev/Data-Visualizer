//! How spread out the values are: standard deviation.

use super::basic::{arithmetic_mean, ensure_not_empty};
use crate::{Dataset, StatsError};

/// Sum of (value - mean)^2 over all values.
fn sum_of_squared_differences(dataset: &Dataset) -> Result<f64, StatsError> {
    let mean = arithmetic_mean(dataset)?;
    Ok(dataset
        .values()
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum())
}

/// Standard deviation when the dataset is the whole population (divides by n).
pub fn population_standard_deviation(dataset: &Dataset) -> Result<f64, StatsError> {
    let sum = sum_of_squared_differences(dataset)?;
    Ok((sum / dataset.len() as f64).sqrt())
}

/// Standard deviation when the dataset is a sample (divides by n - 1).
/// Needs at least 2 values.
pub fn sample_standard_deviation(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    if dataset.len() < 2 {
        return Err(StatsError::NotEnoughValues);
    }
    let sum = sum_of_squared_differences(dataset)?;
    Ok((sum / (dataset.len() - 1) as f64).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    fn assert_close(actual: Result<f64, StatsError>, expected: f64) {
        let actual = actual.unwrap();
        assert!(
            (actual - expected).abs() < 1e-9,
            "{actual} is not close to {expected}"
        );
    }

    // Mean is 5 and the squared differences add up to 32.
    fn example() -> Dataset {
        dataset(vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0])
    }

    #[test]
    fn population_standard_deviation_of_the_example_is_two() {
        assert_close(population_standard_deviation(&example()), 2.0);
    }

    #[test]
    fn sample_standard_deviation_of_the_example() {
        assert_close(
            sample_standard_deviation(&example()),
            (32.0_f64 / 7.0).sqrt(),
        );
    }

    #[test]
    fn one_value_has_no_spread_in_a_population_but_not_in_a_sample() {
        let single = dataset(vec![3.0]);
        assert_close(population_standard_deviation(&single), 0.0);
        assert_eq!(
            sample_standard_deviation(&single),
            Err(StatsError::NotEnoughValues)
        );
    }

    #[test]
    fn empty_dataset_is_an_error() {
        let empty = Dataset::new("empty");
        assert_eq!(
            population_standard_deviation(&empty),
            Err(StatsError::EmptyDataset)
        );
        assert_eq!(
            sample_standard_deviation(&empty),
            Err(StatsError::EmptyDataset)
        );
    }
}
