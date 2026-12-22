//! The `Dataset` model: a named list of numbers the user wants to analyse.

use crate::error::DatasetError;

/// A named list of finite numbers (no NaN, no infinity).
#[derive(Debug, Clone, PartialEq)]
pub struct Dataset {
    name: String,
    values: Vec<f64>,
}

impl Dataset {
    /// Creates an empty dataset, ready for the user to fill in.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            values: Vec::new(),
        }
    }

    /// Creates a dataset from existing values (for example, imported ones).
    pub fn from_values(name: impl Into<String>, values: Vec<f64>) -> Result<Self, DatasetError> {
        if let Some(position) = values.iter().position(|value| !value.is_finite()) {
            return Err(DatasetError::NotFinite { position });
        }
        Ok(Self {
            name: name.into(),
            values,
        })
    }

    /// Adds one value at the end (manual input).
    pub fn push(&mut self, value: f64) -> Result<(), DatasetError> {
        if !value.is_finite() {
            return Err(DatasetError::NotFinite {
                position: self.values.len(),
            });
        }
        self.values.push(value);
        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn rename(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// The values in the order the user entered them.
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// A sorted copy (smallest first). Median and quartiles will need this.
    pub fn sorted_values(&self) -> Vec<f64> {
        let mut sorted = self.values.clone();
        sorted.sort_by(f64::total_cmp);
        sorted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_dataset_is_empty() {
        let dataset = Dataset::new("heights");
        assert!(dataset.is_empty());
        assert_eq!(dataset.name(), "heights");
    }

    #[test]
    fn push_adds_values_in_order() {
        let mut dataset = Dataset::new("scores");
        dataset.push(3.0).unwrap();
        dataset.push(1.0).unwrap();
        assert_eq!(dataset.values(), &[3.0, 1.0]);
    }

    #[test]
    fn rejects_values_that_are_not_finite() {
        let mut dataset = Dataset::new("bad");
        assert_eq!(
            dataset.push(f64::NAN),
            Err(DatasetError::NotFinite { position: 0 })
        );
        let result = Dataset::from_values("bad", vec![1.0, f64::INFINITY]);
        assert_eq!(result, Err(DatasetError::NotFinite { position: 1 }));
    }

    #[test]
    fn sorted_values_does_not_change_the_original_order() {
        let dataset = Dataset::from_values("mixed", vec![3.0, 1.0, 2.0]).unwrap();
        assert_eq!(dataset.sorted_values(), vec![1.0, 2.0, 3.0]);
        assert_eq!(dataset.values(), &[3.0, 1.0, 2.0]);
    }
}
