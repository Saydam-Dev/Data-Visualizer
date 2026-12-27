//! The numbers behind each chart. Nothing is drawn here; the GUI and the
//! exporters take these models and draw them.

pub mod contingency;
pub mod frequency;
pub mod histogram;

pub use contingency::{contingency_table, ContingencyTable};
pub use frequency::{frequency_table, FrequencyEntry, FrequencyTable};
pub use histogram::{histogram, sturges_bin_count, Bin, Histogram};
