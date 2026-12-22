//! A snapshot of every statistic, ready for the summary panel.
//! Each statistic keeps its own `Result`, because some can fail
//! (for example the geometric mean of a dataset that contains 0).

use super::{
    arithmetic_mean, bottom_value, bowley_skewness, geometric_mean, harmonic_mean, median, modes,
    pearson_first_skewness, pearson_second_skewness, population_standard_deviation, quadratic_mean,
    quartiles, sample_standard_deviation, top_value, Quartiles,
};
use crate::{Dataset, StatsError};

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub top_value: Result<f64, StatsError>,
    pub bottom_value: Result<f64, StatsError>,
    pub median: Result<f64, StatsError>,
    pub modes: Result<Vec<f64>, StatsError>,
    pub quartiles: Result<Quartiles, StatsError>,
    pub arithmetic_mean: Result<f64, StatsError>,
    pub geometric_mean: Result<f64, StatsError>,
    pub harmonic_mean: Result<f64, StatsError>,
    pub quadratic_mean: Result<f64, StatsError>,
    pub population_standard_deviation: Result<f64, StatsError>,
    pub sample_standard_deviation: Result<f64, StatsError>,
    pub bowley_skewness: Result<f64, StatsError>,
    pub pearson_first_skewness: Result<f64, StatsError>,
    pub pearson_second_skewness: Result<f64, StatsError>,
}

/// Calculates every statistic for the dataset.
pub fn summarize(dataset: &Dataset) -> Summary {
    Summary {
        count: dataset.len(),
        top_value: top_value(dataset),
        bottom_value: bottom_value(dataset),
        median: median(dataset),
        modes: modes(dataset),
        quartiles: quartiles(dataset),
        arithmetic_mean: arithmetic_mean(dataset),
        geometric_mean: geometric_mean(dataset),
        harmonic_mean: harmonic_mean(dataset),
        quadratic_mean: quadratic_mean(dataset),
        population_standard_deviation: population_standard_deviation(dataset),
        sample_standard_deviation: sample_standard_deviation(dataset),
        bowley_skewness: bowley_skewness(dataset),
        pearson_first_skewness: pearson_first_skewness(dataset),
        pearson_second_skewness: pearson_second_skewness(dataset),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_of_a_normal_dataset() {
        let data =
            Dataset::from_values("test", vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]).unwrap();
        let summary = summarize(&data);
        assert_eq!(summary.count, 8);
        assert_eq!(summary.top_value, Ok(9.0));
        assert_eq!(summary.bottom_value, Ok(2.0));
        assert_eq!(summary.modes, Ok(vec![4.0]));
        assert_eq!(summary.arithmetic_mean, Ok(5.0));
    }

    #[test]
    fn failing_statistics_do_not_stop_the_others() {
        let data = Dataset::from_values("test", vec![0.0, 1.0, 2.0]).unwrap();
        let summary = summarize(&data);
        assert_eq!(summary.geometric_mean, Err(StatsError::NonPositiveValue));
        assert_eq!(summary.harmonic_mean, Err(StatsError::ContainsZero));
        assert_eq!(summary.arithmetic_mean, Ok(1.0));
    }

    #[test]
    fn summary_of_an_empty_dataset_reports_errors_everywhere() {
        let summary = summarize(&Dataset::new("empty"));
        assert_eq!(summary.count, 0);
        assert_eq!(summary.median, Err(StatsError::EmptyDataset));
        assert_eq!(summary.bowley_skewness, Err(StatsError::EmptyDataset));
    }
}
