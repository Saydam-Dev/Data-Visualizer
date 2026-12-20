//! Errors that can happen while importing a file.

use dv_core::DatasetError;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum ImportError {
    /// The file could not be opened or read.
    Io(String),
    /// The file type is not one we can import (we look at the extension).
    UnsupportedFormat(String),
    /// Typed-in text contained no numbers at all.
    NoValues,
    /// The file contains nothing.
    EmptyFile,
    /// The file could not be read as CSV (for example rows of different lengths).
    Csv(String),
    /// The file could not be read as an Excel workbook.
    Excel(String),
    /// The file could not be read as JSON.
    Json(String),
    /// The JSON is valid but not shaped like {"name": [1, 2, 3]}.
    InvalidFormat(String),
    /// A cell is not a number. `row` and `column` start at 1 and count the header row.
    NotANumber {
        row: usize,
        column: usize,
        text: String,
    },
    /// A number was read but the dataset refuses it (for example NaN).
    InvalidValue(DatasetError),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Io(message) => write!(f, "could not open the file: {message}"),
            ImportError::UnsupportedFormat(extension) => {
                write!(
                    f,
                    "files of type \"{extension}\" cannot be imported (use CSV, JSON or XLSX)"
                )
            }
            ImportError::NoValues => write!(f, "no numbers were found"),
            ImportError::EmptyFile => write!(f, "the file is empty"),
            ImportError::Csv(message) => write!(f, "could not read the CSV file: {message}"),
            ImportError::Excel(message) => write!(f, "could not read the Excel file: {message}"),
            ImportError::Json(message) => write!(f, "could not read the JSON file: {message}"),
            ImportError::InvalidFormat(message) => write!(f, "unexpected JSON format: {message}"),
            ImportError::NotANumber { row, column, text } => {
                write!(f, "row {row}, column {column}: \"{text}\" is not a number")
            }
            ImportError::InvalidValue(error) => write!(f, "invalid value: {error}"),
        }
    }
}

impl std::error::Error for ImportError {}
