//! Frequency table: each distinct value, how often it appears and its share
//! of the whole. The stick chart draws the counts, the pie chart the shares.

use crate::stats::value_counts;
use crate::{Dataset, StatsError};

#[derive(Debug, Clone, PartialEq)]
pub struct FrequencyEntry {
    pub value: f64,
    pub count: usize,
    /// Between 0 and 1: `count` divided by the number of values.
    pub share: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrequencyTable {
    /// Smallest value first.
    pub entries: Vec<FrequencyEntry>,
}

pub fn frequency_table(dataset: &Dataset) -> Result<FrequencyTable, StatsError> {
    if dataset.is_empty() {
        return Err(StatsError::EmptyDataset);
    }

    let total = dataset.len() as f64;
    let entries = value_counts(dataset)
        .into_iter()
        .map(|(value, count)| FrequencyEntry {
            value,
            count,
            share: count as f64 / total,
        })
        .collect();

    Ok(FrequencyTable { entries })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_shares_of_each_distinct_value() {
        let data = Dataset::from_values("test", vec![4.0, 2.0, 4.0, 5.0, 4.0]).unwrap();
        let table = frequency_table(&data).unwrap();

        let values: Vec<f64> = table.entries.iter().map(|entry| entry.value).collect();
        let counts: Vec<usize> = table.entries.iter().map(|entry| entry.count).collect();
        assert_eq!(values, vec![2.0, 4.0, 5.0]);
        assert_eq!(counts, vec![1, 3, 1]);
        assert_eq!(table.entries[1].share, 0.6);
    }

    #[test]
    fn shares_add_up_to_one() {
        let data = Dataset::from_values("test", vec![1.0, 2.0, 3.0, 3.0, 7.0, 7.0, 7.0]).unwrap();
        let total: f64 = frequency_table(&data)
            .unwrap()
            .entries
            .iter()
            .map(|e| e.share)
            .sum();
        assert!((total - 1.0).abs() < 1e-9);
    }

    #[test]
    fn empty_dataset_is_an_error() {
        assert_eq!(
            frequency_table(&Dataset::new("empty")),
            Err(StatsError::EmptyDataset)
        );
    }
}
