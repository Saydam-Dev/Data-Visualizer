//! Reading datasets from files (CSV, JSON and XLSX) and turning typed-in text into a dataset.

mod columns;
mod csv_import;
mod error;
mod file_import;
mod json_import;
mod manual_input;
mod xlsx_import;

pub use csv_import::read_csv;
pub use error::ImportError;
pub use file_import::import_file;
pub use json_import::read_json;
pub use manual_input::dataset_from_text;
pub use xlsx_import::read_xlsx;
