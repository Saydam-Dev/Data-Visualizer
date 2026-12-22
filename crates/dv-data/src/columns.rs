//! Shared step for table-like files (CSV, XLSX): columns of numbers become datasets.

use crate::ImportError;
use dv_core::Dataset;

/// Builds one `Dataset` per column. A column without a (non-empty) name
/// is called "Column 1", "Column 2", and so on.
pub(crate) fn build_datasets(
    names: &[String],
    columns: Vec<Vec<f64>>,
) -> Result<Vec<Dataset>, ImportError> {
    columns
        .into_iter()
        .enumerate()
        .map(|(index, values)| {
            let name = match names.get(index) {
                Some(name) if !name.is_empty() => name.clone(),
                _ => format!("Column {}", index + 1),
            };
            Dataset::from_values(name, values).map_err(ImportError::InvalidValue)
        })
        .collect()
}
