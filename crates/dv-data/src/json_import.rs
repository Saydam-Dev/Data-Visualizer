//! JSON import. The file is an object where each key is a dataset name
//! and each value is a list of numbers:
//!
//! ```json
//! { "heights": [170, 180.5], "weights": [65, 80] }
//! ```

use crate::ImportError;
use dv_core::Dataset;
use serde_json::Value;
use std::io::Read;

/// Reads a JSON file into one `Dataset` per key, in the order of the file.
pub fn read_json(reader: impl Read) -> Result<Vec<Dataset>, ImportError> {
    let json: Value =
        serde_json::from_reader(reader).map_err(|error| ImportError::Json(error.to_string()))?;

    let object = json.as_object().ok_or_else(|| {
        ImportError::InvalidFormat("expected an object like {\"name\": [1, 2, 3]}".to_string())
    })?;
    if object.is_empty() {
        return Err(ImportError::EmptyFile);
    }

    object
        .iter()
        .map(|(name, value)| dataset_from_json(name, value))
        .collect()
}

/// Turns one key and its list of numbers into a `Dataset`.
fn dataset_from_json(name: &str, value: &Value) -> Result<Dataset, ImportError> {
    let items = value.as_array().ok_or_else(|| {
        ImportError::InvalidFormat(format!("\"{name}\" must be a list of numbers"))
    })?;

    let mut values = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let number = item.as_f64().ok_or_else(|| {
            ImportError::InvalidFormat(format!("\"{name}\": item {} is not a number", index + 1))
        })?;
        values.push(number);
    }

    Dataset::from_values(name, values).map_err(ImportError::InvalidValue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_datasets_in_file_order() {
        let file = r#"{ "heights": [170, 180.5], "ages": [30, 25] }"#;
        let datasets = read_json(file.as_bytes()).unwrap();
        assert_eq!(datasets.len(), 2);
        assert_eq!(datasets[0].name(), "heights");
        assert_eq!(datasets[0].values(), &[170.0, 180.5]);
        assert_eq!(datasets[1].name(), "ages");
    }

    #[test]
    fn a_top_level_list_is_rejected() {
        let error = read_json("[1, 2, 3]".as_bytes()).unwrap_err();
        assert!(matches!(error, ImportError::InvalidFormat(_)));
    }

    #[test]
    fn a_value_that_is_not_a_list_is_rejected() {
        let error = read_json(r#"{ "a": 5 }"#.as_bytes()).unwrap_err();
        assert!(matches!(error, ImportError::InvalidFormat(_)));
    }

    #[test]
    fn an_item_that_is_not_a_number_says_which_one() {
        let error = read_json(r#"{ "a": [1, "two"] }"#.as_bytes()).unwrap_err();
        let expected = ImportError::InvalidFormat("\"a\": item 2 is not a number".to_string());
        assert_eq!(error, expected);
    }

    #[test]
    fn broken_json_is_reported() {
        let error = read_json("{ not json".as_bytes()).unwrap_err();
        assert!(matches!(error, ImportError::Json(_)));
    }

    #[test]
    fn an_empty_object_is_an_empty_file() {
        assert_eq!(read_json("{}".as_bytes()), Err(ImportError::EmptyFile));
    }
}
