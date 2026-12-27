//! XLSX import: the first sheet is read, every column becomes one dataset,
//! and every cell must be a number.

use crate::columns::build_datasets;
use crate::ImportError;
use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
use dv_core::Dataset;
use std::io::{Read, Seek};

/// Reads the first sheet of an Excel workbook into one `Dataset` per column.
///
/// With `has_header` the first row gives the dataset names.
pub fn read_xlsx(reader: impl Read + Seek, has_header: bool) -> Result<Vec<Dataset>, ImportError> {
    let excel_error = |error: &dyn std::fmt::Display| ImportError::Excel(error.to_string());

    let mut workbook: Xlsx<_> = open_workbook_from_rs(reader).map_err(|e| excel_error(&e))?;
    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or(ImportError::EmptyFile)?;
    let range = workbook
        .worksheet_range(&sheet_name)
        .map_err(|e| excel_error(&e))?;
    if range.is_empty() {
        return Err(ImportError::EmptyFile);
    }

    // The range starts at the first used cell, so add its position back
    // to report row and column numbers the way Excel shows them.
    let (first_row, first_column) = range.start().unwrap_or((0, 0));

    let mut names: Vec<String> = Vec::new();
    let mut columns: Vec<Vec<f64>> = vec![Vec::new(); range.width()];

    for (index, row) in range.rows().enumerate() {
        if index == 0 && has_header {
            names = row
                .iter()
                .map(|cell| cell.to_string().trim().to_string())
                .collect();
            continue;
        }
        for (column_index, cell) in row.iter().enumerate() {
            let number = cell_to_number(cell).ok_or_else(|| ImportError::NotANumber {
                row: first_row as usize + index + 1,
                column: first_column as usize + column_index + 1,
                text: cell.to_string(),
            })?;
            columns[column_index].push(number);
        }
    }

    build_datasets(&names, columns)
}

/// Numbers, and text that looks like a number, are accepted; anything else is not.
fn cell_to_number(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(number) => Some(*number),
        Data::Int(number) => Some(*number as f64),
        Data::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_xlsxwriter::Workbook;
    use std::io::Cursor;

    /// Builds a workbook in memory. Each inner list is one row of cells.
    fn workbook_bytes(rows: &[Vec<Cell>]) -> Vec<u8> {
        let mut workbook = Workbook::new();
        let sheet = workbook.add_worksheet();
        for (row, cells) in rows.iter().enumerate() {
            for (column, cell) in cells.iter().enumerate() {
                match cell {
                    Cell::Number(number) => {
                        sheet.write(row as u32, column as u16, *number).unwrap()
                    }
                    Cell::Text(text) => sheet.write(row as u32, column as u16, *text).unwrap(),
                };
            }
        }
        workbook.save_to_buffer().unwrap()
    }

    enum Cell {
        Number(f64),
        Text(&'static str),
    }

    #[test]
    fn reads_columns_with_a_header() {
        let bytes = workbook_bytes(&[
            vec![Cell::Text("height"), Cell::Text("weight")],
            vec![Cell::Number(170.0), Cell::Number(65.5)],
            vec![Cell::Number(180.0), Cell::Number(80.0)],
        ]);
        let datasets = read_xlsx(Cursor::new(bytes), true).unwrap();
        assert_eq!(datasets.len(), 2);
        assert_eq!(datasets[0].name(), "height");
        assert_eq!(datasets[0].values(), &[170.0, 180.0]);
        assert_eq!(datasets[1].values(), &[65.5, 80.0]);
    }

    #[test]
    fn without_a_header_columns_are_numbered() {
        let bytes = workbook_bytes(&[vec![Cell::Number(1.0)], vec![Cell::Number(2.0)]]);
        let datasets = read_xlsx(Cursor::new(bytes), false).unwrap();
        assert_eq!(datasets[0].name(), "Column 1");
        assert_eq!(datasets[0].values(), &[1.0, 2.0]);
    }

    #[test]
    fn a_text_cell_reports_where_it_is() {
        let bytes = workbook_bytes(&[
            vec![Cell::Text("a")],
            vec![Cell::Number(1.0)],
            vec![Cell::Text("oops")],
        ]);
        let error = read_xlsx(Cursor::new(bytes), true).unwrap_err();
        let expected = ImportError::NotANumber {
            row: 3,
            column: 1,
            text: "oops".to_string(),
        };
        assert_eq!(error, expected);
    }

    #[test]
    fn a_file_that_is_not_a_workbook_is_reported() {
        let error = read_xlsx(Cursor::new(b"not a workbook".to_vec()), true).unwrap_err();
        assert!(matches!(error, ImportError::Excel(_)));
    }
}
