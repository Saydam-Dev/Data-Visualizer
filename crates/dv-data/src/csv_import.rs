//! CSV import: every column becomes one dataset, and every cell must be a number.

use crate::columns::build_datasets;
use crate::ImportError;
use dv_core::Dataset;
use std::io::Read;

/// Reads a CSV file into one `Dataset` per column.
///
/// With `has_header` the first row gives the dataset names; otherwise the
/// datasets are called "Column 1", "Column 2", and so on.
pub fn read_csv(reader: impl Read, has_header: bool) -> Result<Vec<Dataset>, ImportError> {
    let mut csv_reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(reader);

    let mut names: Vec<String> = Vec::new();
    let mut columns: Vec<Vec<f64>> = Vec::new();

    for (index, record) in csv_reader.records().enumerate() {
        let record = record.map_err(|error| ImportError::Csv(error.to_string()))?;
        let row = index + 1;

        if index == 0 {
            columns = vec![Vec::new(); record.len()];
            if has_header {
                names = record.iter().map(|name| name.trim().to_string()).collect();
                continue;
            }
        }

        for (column_index, cell) in record.iter().enumerate() {
            let number = cell
                .trim()
                .parse::<f64>()
                .map_err(|_| ImportError::NotANumber {
                    row,
                    column: column_index + 1,
                    text: cell.to_string(),
                })?;
            columns[column_index].push(number);
        }
    }

    if columns.is_empty() {
        return Err(ImportError::EmptyFile);
    }

    build_datasets(&names, columns)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_columns_with_a_header() {
        let file = "height,weight\n170,65.5\n180,80\n";
        let datasets = read_csv(file.as_bytes(), true).unwrap();
        assert_eq!(datasets.len(), 2);
        assert_eq!(datasets[0].name(), "height");
        assert_eq!(datasets[0].values(), &[170.0, 180.0]);
        assert_eq!(datasets[1].name(), "weight");
        assert_eq!(datasets[1].values(), &[65.5, 80.0]);
    }

    #[test]
    fn without_a_header_the_first_row_is_data_and_columns_are_numbered() {
        let datasets = read_csv("1,2\n3,4\n".as_bytes(), false).unwrap();
        assert_eq!(datasets[0].name(), "Column 1");
        assert_eq!(datasets[0].values(), &[1.0, 3.0]);
        assert_eq!(datasets[1].name(), "Column 2");
    }

    #[test]
    fn a_cell_that_is_not_a_number_reports_where_it_is() {
        let error = read_csv("a,b\n1,2\n3,oops\n".as_bytes(), true).unwrap_err();
        let expected = ImportError::NotANumber {
            row: 3,
            column: 2,
            text: "oops".to_string(),
        };
        assert_eq!(error, expected);
    }

    #[test]
    fn rows_of_different_lengths_are_rejected() {
        let error = read_csv("1,2\n3\n".as_bytes(), false).unwrap_err();
        assert!(matches!(error, ImportError::Csv(_)));
    }

    #[test]
    fn nan_is_rejected_by_the_dataset() {
        let error = read_csv("NaN\n".as_bytes(), false).unwrap_err();
        assert!(matches!(error, ImportError::InvalidValue(_)));
    }

    #[test]
    fn a_byte_order_mark_at_the_start_is_ignored() {
        // Excel adds this invisible marker when saving "CSV UTF-8".
        let file = "\u{feff}height\n170\n";
        let datasets = read_csv(file.as_bytes(), true).unwrap();
        assert_eq!(datasets[0].name(), "height");

        let datasets = read_csv("\u{feff}1\n2\n".as_bytes(), false).unwrap();
        assert_eq!(datasets[0].values(), &[1.0, 2.0]);
    }

    #[test]
    fn empty_file_is_an_error() {
        assert_eq!(read_csv("".as_bytes(), true), Err(ImportError::EmptyFile));
    }
}
