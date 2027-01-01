//! # Hosted::Markdown::Table::Table: a compact pipe table builder
//!
//! ## Contract
//!
//! - `TableTableRow`: a compact pipe table being assembled header, separator
//!   and rows.
//! - `New::Fn`, `Align::Fn`, `Row::Fn`, `Text::Fn`: the builder methods.
//!
//! ## Limits
//!
//! - Pure string assembly; no validation of cell counts or alignment syntax.

pub mod Align;

pub mod New;

pub mod Row;

pub mod Text;

/// A compact pipe table being assembled header, separator and rows.
pub struct TableTableRow {
	Lines: Vec<String>,
}
