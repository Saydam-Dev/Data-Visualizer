//! Manual input: the user types numbers into a text box.

use crate::ImportError;
use dv_core::Dataset;

/// Turns typed text into a dataset. Numbers can be separated by commas,
/// semicolons, spaces or new lines, in any mix: "1, 2, 3.5\n4 5".
/// The decimal separator is a dot.
pub fn dataset_from_text(name: &str, text: &str) -> Result<Dataset, ImportError> {
    let mut values = Vec::new();

    for (line_index, line) in text.lines().enumerate() {
        let tokens = line
            .split(|character: char| {
                character == ',' || character == ';' || character.is_whitespace()
            })
            .filter(|token| !token.is_empty());

        for (token_index, token) in tokens.enumerate() {
            let number = token.parse::<f64>().map_err(|_| ImportError::NotANumber {
                row: line_index + 1,
                column: token_index + 1,
                text: token.to_string(),
            })?;
            values.push(number);
        }
    }

    if values.is_empty() {
        return Err(ImportError::NoValues);
    }
    Dataset::from_values(name, values).map_err(ImportError::InvalidValue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_commas_semicolons_spaces_and_new_lines() {
        let dataset = dataset_from_text("typed", "1, 2, 3.5\n4;5  6").unwrap();
        assert_eq!(dataset.name(), "typed");
        assert_eq!(dataset.values(), &[1.0, 2.0, 3.5, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn a_word_reports_its_line_and_position() {
        let error = dataset_from_text("typed", "1 2\n3 four").unwrap_err();
        let expected = ImportError::NotANumber {
            row: 2,
            column: 2,
            text: "four".to_string(),
        };
        assert_eq!(error, expected);
    }

    #[test]
    fn text_without_numbers_is_an_error() {
        assert_eq!(dataset_from_text("typed", ""), Err(ImportError::NoValues));
        assert_eq!(
            dataset_from_text("typed", " \n , ; "),
            Err(ImportError::NoValues)
        );
    }

    #[test]
    fn nan_is_rejected_by_the_dataset() {
        let error = dataset_from_text("typed", "1 NaN").unwrap_err();
        assert!(matches!(error, ImportError::InvalidValue(_)));
    }
}
