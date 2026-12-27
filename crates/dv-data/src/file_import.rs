//! Opens a file and picks the right importer from its extension.

use crate::{read_csv, read_json, read_xlsx, ImportError};
use dv_core::Dataset;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Imports a `.csv`, `.json` or `.xlsx` file. `has_header` says whether the
/// first row holds names (it only matters for CSV and XLSX).
pub fn import_file(path: &Path, has_header: bool) -> Result<Vec<Dataset>, ImportError> {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    // Check the type first, so an unsupported file is not opened for nothing.
    if !matches!(extension.as_str(), "csv" | "json" | "xlsx") {
        return Err(ImportError::UnsupportedFormat(extension));
    }

    let file = File::open(path).map_err(|error| ImportError::Io(error.to_string()))?;
    let reader = BufReader::new(file);

    match extension.as_str() {
        "csv" => read_csv(reader, has_header),
        "json" => read_json(reader),
        _ => read_xlsx(reader, has_header),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn picks_csv_and_json_by_extension_in_any_letter_case() {
        let folder = tempfile::tempdir().unwrap();

        let csv_path = folder.path().join("data.CSV");
        fs::write(&csv_path, "x\n1\n2\n").unwrap();
        assert_eq!(
            import_file(&csv_path, true).unwrap()[0].values(),
            &[1.0, 2.0]
        );

        let json_path = folder.path().join("data.json");
        fs::write(&json_path, r#"{ "y": [3, 4] }"#).unwrap();
        assert_eq!(
            import_file(&json_path, true).unwrap()[0].values(),
            &[3.0, 4.0]
        );
    }

    #[test]
    fn unknown_extensions_are_refused() {
        let error = import_file(Path::new("notes.txt"), true).unwrap_err();
        assert_eq!(error, ImportError::UnsupportedFormat("txt".to_string()));
    }

    #[test]
    fn a_missing_file_is_an_io_error() {
        let error = import_file(Path::new("does-not-exist.csv"), true).unwrap_err();
        assert!(matches!(error, ImportError::Io(_)));
    }
}
