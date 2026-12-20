//! Quartiles: the values that cut the sorted data into four equal parts.

use super::basic::{ensure_not_empty, median_of_sorted};
use crate::{Dataset, StatsError};

/// The three quartiles. `q2` is the median.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quartiles {
    pub q1: f64,
    pub q2: f64,
    pub q3: f64,
}

/// Textbook method: split the sorted values into a lower and an upper half
/// (the middle value is left out when the count is odd), then q1 is the median
/// of the lower half and q3 the median of the upper half.
/// Needs at least 2 values.
pub fn quartiles(dataset: &Dataset) -> Result<Quartiles, StatsError> {
    ensure_not_empty(dataset)?;
    if dataset.len() < 2 {
        return Err(StatsError::NotEnoughValues);
    }

    let sorted = dataset.sorted_values();
    let half = sorted.len() / 2;
    let lower_half = &sorted[..half];
    let upper_half = &sorted[sorted.len() - half..];

    Ok(Quartiles {
        q1: median_of_sorted(lower_half),
        q2: median_of_sorted(&sorted),
        q3: median_of_sorted(upper_half),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    #[test]
    fn even_count_splits_into_two_equal_halves() {
        let data = dataset(vec![8.0, 1.0, 2.0, 7.0, 3.0, 6.0, 4.0, 5.0]);
        let expected = Quartiles {
            q1: 2.5,
            q2: 4.5,
            q3: 6.5,
        };
        assert_eq!(quartiles(&data), Ok(expected));
    }

    #[test]
    fn odd_count_leaves_the_middle_value_out_of_both_halves() {
        let data = dataset(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        let expected = Quartiles {
            q1: 2.0,
            q2: 4.0,
            q3: 6.0,
        };
        assert_eq!(quartiles(&data), Ok(expected));
    }

    #[test]
    fn needs_at_least_two_values() {
        assert_eq!(
            quartiles(&Dataset::new("empty")),
            Err(StatsError::EmptyDataset)
        );
        assert_eq!(
            quartiles(&dataset(vec![1.0])),
            Err(StatsError::NotEnoughValues)
        );
    }
}
