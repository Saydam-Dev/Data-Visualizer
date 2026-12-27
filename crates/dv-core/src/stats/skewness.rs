//! Skewness: positive means a longer tail toward high values (right skew),
//! negative means a longer tail toward low values (left skew).

use super::basic::{arithmetic_mean, median};
use super::mode::modes;
use super::quartiles::quartiles;
use super::spread::population_standard_deviation;
use crate::{Dataset, StatsError};

/// Bowley's measure: (Q3 + Q1 - 2*Q2) / (Q3 - Q1).
pub fn bowley_skewness(dataset: &Dataset) -> Result<f64, StatsError> {
    let quartiles = quartiles(dataset)?;
    let interquartile_range = quartiles.q3 - quartiles.q1;
    if interquartile_range == 0.0 {
        return Err(StatsError::ZeroSpread);
    }
    Ok((quartiles.q3 + quartiles.q1 - 2.0 * quartiles.q2) / interquartile_range)
}

/// Pearson's first coefficient: (mean - mode) / standard deviation.
/// Needs exactly one mode. Uses the population standard deviation.
pub fn pearson_first_skewness(dataset: &Dataset) -> Result<f64, StatsError> {
    let mode = match modes(dataset)?.as_slice() {
        [single_mode] => *single_mode,
        _ => return Err(StatsError::NoUniqueMode),
    };
    divide_by_spread(arithmetic_mean(dataset)? - mode, dataset)
}

/// Pearson's second coefficient: 3 * (mean - median) / standard deviation.
/// Uses the population standard deviation.
pub fn pearson_second_skewness(dataset: &Dataset) -> Result<f64, StatsError> {
    let mean_minus_median = arithmetic_mean(dataset)? - median(dataset)?;
    divide_by_spread(3.0 * mean_minus_median, dataset)
}

/// Divides by the population standard deviation, failing when it is 0.
fn divide_by_spread(numerator: f64, dataset: &Dataset) -> Result<f64, StatsError> {
    let standard_deviation = population_standard_deviation(dataset)?;
    if standard_deviation == 0.0 {
        return Err(StatsError::ZeroSpread);
    }
    Ok(numerator / standard_deviation)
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

    // mean 5, median 4.5, mode 4, standard deviation 2, quartiles 4 / 4.5 / 6.
    fn example() -> Dataset {
        dataset(vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0])
    }

    #[test]
    fn bowley_of_the_example() {
        assert_close(bowley_skewness(&example()), 0.5);
    }

    #[test]
    fn pearson_first_of_the_example() {
        assert_close(pearson_first_skewness(&example()), 0.5);
    }

    #[test]
    fn pearson_second_of_the_example() {
        assert_close(pearson_second_skewness(&example()), 0.75);
    }

    #[test]
    fn symmetric_data_has_no_skew() {
        let symmetric = dataset(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_close(bowley_skewness(&symmetric), 0.0);
        assert_close(pearson_second_skewness(&symmetric), 0.0);
    }

    #[test]
    fn identical_values_have_zero_spread() {
        let flat = dataset(vec![3.0, 3.0, 3.0, 3.0]);
        assert_eq!(bowley_skewness(&flat), Err(StatsError::ZeroSpread));
        assert_eq!(pearson_second_skewness(&flat), Err(StatsError::ZeroSpread));
    }

    #[test]
    fn pearson_first_needs_exactly_one_mode() {
        let two_modes = dataset(vec![1.0, 1.0, 2.0, 2.0, 3.0]);
        assert_eq!(
            pearson_first_skewness(&two_modes),
            Err(StatsError::NoUniqueMode)
        );
        let no_mode = dataset(vec![1.0, 2.0, 3.0]);
        assert_eq!(pearson_first_skewness(&no_mode), Err(StatsError::NoMode));
    }
}
