//! Histogram: how many values fall into each equally wide bin.

use crate::stats::{bottom_value, top_value};
use crate::{Dataset, StatsError};

/// One bar of the histogram: values from `start` up to (but not including) `end`.
/// The last bin also includes its `end`, so the top value is counted.
#[derive(Debug, Clone, PartialEq)]
pub struct Bin {
    pub start: f64,
    pub end: f64,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    pub bins: Vec<Bin>,
}

/// A good default number of bins: Sturges' rule, ceil(log2(n) + 1).
pub fn sturges_bin_count(value_count: usize) -> usize {
    if value_count <= 1 {
        return 1;
    }
    ((value_count as f64).log2() + 1.0).ceil() as usize
}

/// Sorts the values into `bin_count` equally wide bins between the
/// bottom value and the top value.
pub fn histogram(dataset: &Dataset, bin_count: usize) -> Result<Histogram, StatsError> {
    if bin_count == 0 {
        return Err(StatsError::ZeroBins);
    }
    let bottom = bottom_value(dataset)?;
    let top = top_value(dataset)?;

    // All values equal: there is nothing to spread, so use a single bin.
    if top == bottom {
        let bin = Bin {
            start: bottom,
            end: top,
            count: dataset.len(),
        };
        return Ok(Histogram { bins: vec![bin] });
    }

    let width = (top - bottom) / bin_count as f64;
    let mut bins: Vec<Bin> = (0..bin_count)
        .map(|index| Bin {
            start: bottom + width * index as f64,
            end: bottom + width * (index + 1) as f64,
            count: 0,
        })
        .collect();

    for &value in dataset.values() {
        // The top value would land one past the last bin, so cap the index.
        let index = (((value - bottom) / width) as usize).min(bin_count - 1);
        bins[index].count += 1;
    }

    Ok(Histogram { bins })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    fn counts(histogram: &Histogram) -> Vec<usize> {
        histogram.bins.iter().map(|bin| bin.count).collect()
    }

    #[test]
    fn one_to_ten_in_three_bins() {
        let data = dataset((1..=10).map(f64::from).collect());
        let result = histogram(&data, 3).unwrap();
        assert_eq!(counts(&result), vec![3, 3, 4]);
        assert_eq!(result.bins[0].start, 1.0);
        assert_eq!(result.bins[2].end, 10.0);
    }

    #[test]
    fn every_value_is_counted_exactly_once() {
        let data = dataset(vec![0.1, 0.7, 2.5, 2.5, 9.9, 10.0, 4.4]);
        let total: usize = histogram(&data, 4)
            .unwrap()
            .bins
            .iter()
            .map(|bin| bin.count)
            .sum();
        assert_eq!(total, data.len());
    }

    #[test]
    fn identical_values_make_a_single_bin() {
        let result = histogram(&dataset(vec![5.0, 5.0, 5.0]), 4).unwrap();
        assert_eq!(counts(&result), vec![3]);
    }

    #[test]
    fn zero_bins_and_empty_datasets_are_errors() {
        assert_eq!(histogram(&dataset(vec![1.0]), 0), Err(StatsError::ZeroBins));
        assert_eq!(
            histogram(&Dataset::new("empty"), 3),
            Err(StatsError::EmptyDataset)
        );
    }

    #[test]
    fn sturges_rule() {
        assert_eq!(sturges_bin_count(0), 1);
        assert_eq!(sturges_bin_count(1), 1);
        assert_eq!(sturges_bin_count(8), 4);
        assert_eq!(sturges_bin_count(10), 5);
    }
}
