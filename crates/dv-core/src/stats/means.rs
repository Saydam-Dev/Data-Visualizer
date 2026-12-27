//! The other means: geometric, harmonic and quadratic (RMS).

use super::basic::ensure_not_empty;
use crate::{Dataset, StatsError};

/// The n-th root of the product of all values. Needs every value above 0.
pub fn geometric_mean(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    if dataset.values().iter().any(|&value| value <= 0.0) {
        return Err(StatsError::NonPositiveValue);
    }
    // Averaging the logarithms avoids overflow on long lists of big numbers.
    let sum_of_logs: f64 = dataset.values().iter().map(|value| value.ln()).sum();
    Ok((sum_of_logs / dataset.len() as f64).exp())
}

/// How many values there are divided by the sum of their inverses (1/x).
/// Cannot be calculated when a value is 0.
pub fn harmonic_mean(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    if dataset.values().contains(&0.0) {
        return Err(StatsError::ContainsZero);
    }
    let sum_of_inverses: f64 = dataset.values().iter().map(|value| 1.0 / value).sum();
    Ok(dataset.len() as f64 / sum_of_inverses)
}

/// The square root of the average of the squared values (also called RMS).
pub fn quadratic_mean(dataset: &Dataset) -> Result<f64, StatsError> {
    ensure_not_empty(dataset)?;
    let sum_of_squares: f64 = dataset.values().iter().map(|value| value * value).sum();
    Ok((sum_of_squares / dataset.len() as f64).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    /// Floating point results can differ in the last digits, so compare loosely.
    fn assert_close(actual: Result<f64, StatsError>, expected: f64) {
        let actual = actual.unwrap();
        assert!(
            (actual - expected).abs() < 1e-9,
            "{actual} is not close to {expected}"
        );
    }

    #[test]
    fn geometric_mean_of_two_and_eight_is_four() {
        assert_close(geometric_mean(&dataset(vec![2.0, 8.0])), 4.0);
    }

    #[test]
    fn harmonic_mean_of_one_two_four() {
        assert_close(harmonic_mean(&dataset(vec![1.0, 2.0, 4.0])), 3.0 / 1.75);
    }

    #[test]
    fn quadratic_mean_of_one_and_seven_is_five() {
        assert_close(quadratic_mean(&dataset(vec![1.0, 7.0])), 5.0);
    }

    #[test]
    fn geometric_mean_rejects_zero_and_negative_values() {
        assert_eq!(
            geometric_mean(&dataset(vec![1.0, 0.0])),
            Err(StatsError::NonPositiveValue)
        );
        assert_eq!(
            geometric_mean(&dataset(vec![1.0, -2.0])),
            Err(StatsError::NonPositiveValue)
        );
    }

    #[test]
    fn harmonic_mean_rejects_zero() {
        assert_eq!(
            harmonic_mean(&dataset(vec![1.0, 0.0])),
            Err(StatsError::ContainsZero)
        );
    }

    #[test]
    fn empty_dataset_is_an_error() {
        let empty = Dataset::new("empty");
        assert_eq!(geometric_mean(&empty), Err(StatsError::EmptyDataset));
        assert_eq!(harmonic_mean(&empty), Err(StatsError::EmptyDataset));
        assert_eq!(quadratic_mean(&empty), Err(StatsError::EmptyDataset));
    }
}
