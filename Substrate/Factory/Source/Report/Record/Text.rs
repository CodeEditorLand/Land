//! # Factory::Report::Record::Text: render one record
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: renders the row as one tab-separated line through
//!   `Evidential::Record::Row::Line`.
//!
//! ## Limits
//!
//! - Delegates joining and cleaning to the canonical record row.

/// Render the record as one tab-separated line.
pub fn Fn(Record:&super::Struct) -> String {

	Evidential::Record::Row::Line(Record)
}
