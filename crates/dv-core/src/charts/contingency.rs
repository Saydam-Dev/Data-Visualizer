//! Contingency table: counts how often each pair of values appears together.
//! The i-th value of one dataset is paired with the i-th value of the other.

use crate::stats::value_counts;
use crate::{Dataset, StatsError};

#[derive(Debug, Clone, PartialEq)]
pub struct ContingencyTable {
    /// Distinct values of the first dataset, smallest first (one per row).
    pub row_values: Vec<f64>,
    /// Distinct values of the second dataset, smallest first (one per column).
    pub column_values: Vec<f64>,
    /// `counts[row][column]`: how many pairs have that row value and column value.
    pub counts: Vec<Vec<usize>>,
}

impl ContingencyTable {
    pub fn row_total(&self, row: usize) -> usize {
        self.counts[row].iter().sum()
    }

    pub fn column_total(&self, column: usize) -> usize {
        self.counts.iter().map(|row| row[column]).sum()
    }

    pub fn grand_total(&self) -> usize {
        self.counts.iter().flatten().sum()
    }
}

/// Cross-counts two datasets of the same length.
pub fn contingency_table(
    rows: &Dataset,
    columns: &Dataset,
) -> Result<ContingencyTable, StatsError> {
    if rows.is_empty() || columns.is_empty() {
        return Err(StatsError::EmptyDataset);
    }
    if rows.len() != columns.len() {
        return Err(StatsError::LengthMismatch);
    }

    let row_values = distinct_values(rows);
    let column_values = distinct_values(columns);
    let mut counts = vec![vec![0; column_values.len()]; row_values.len()];

    for (&row_value, &column_value) in rows.values().iter().zip(columns.values()) {
        let row = index_of(&row_values, row_value);
        let column = index_of(&column_values, column_value);
        counts[row][column] += 1;
    }

    Ok(ContingencyTable {
        row_values,
        column_values,
        counts,
    })
}

fn distinct_values(dataset: &Dataset) -> Vec<f64> {
    value_counts(dataset)
        .into_iter()
        .map(|(value, _)| value)
        .collect()
}

/// Position of a value in a list built from the same dataset, so it is always there.
fn index_of(values: &[f64], target: f64) -> usize {
    values
        .iter()
        .position(|&value| value == target)
        .expect("value comes from the same dataset")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dataset(values: Vec<f64>) -> Dataset {
        Dataset::from_values("test", values).unwrap()
    }

    #[test]
    fn counts_each_pair() {
        let rows = dataset(vec![1.0, 1.0, 2.0, 2.0, 2.0]);
        let columns = dataset(vec![10.0, 20.0, 10.0, 10.0, 20.0]);
        let table = contingency_table(&rows, &columns).unwrap();

        assert_eq!(table.row_values, vec![1.0, 2.0]);
        assert_eq!(table.column_values, vec![10.0, 20.0]);
        assert_eq!(table.counts, vec![vec![1, 1], vec![2, 1]]);
    }

    #[test]
    fn totals() {
        let rows = dataset(vec![1.0, 1.0, 2.0, 2.0, 2.0]);
        let columns = dataset(vec![10.0, 20.0, 10.0, 10.0, 20.0]);
        let table = contingency_table(&rows, &columns).unwrap();

        assert_eq!(table.row_total(0), 2);
        assert_eq!(table.row_total(1), 3);
        assert_eq!(table.column_total(0), 3);
        assert_eq!(table.column_total(1), 2);
        assert_eq!(table.grand_total(), 5);
    }

    #[test]
    fn datasets_of_different_lengths_are_rejected() {
        let result = contingency_table(&dataset(vec![1.0, 2.0]), &dataset(vec![1.0]));
        assert_eq!(result, Err(StatsError::LengthMismatch));
    }

    #[test]
    fn empty_datasets_are_rejected() {
        let result = contingency_table(&Dataset::new("a"), &Dataset::new("b"));
        assert_eq!(result, Err(StatsError::EmptyDataset));
    }
}
