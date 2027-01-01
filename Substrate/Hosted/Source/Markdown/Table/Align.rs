//! # Hosted::Markdown::Table::Align: one table column's alignment
//!
//! ## Contract
//!
//! - `TableAlign`: `Plain` (no colon), `Left` (leading colon), `Right` (trailing
//!   colon) or `Center` (colon at both ends).
//!
//! ## Limits
//!
//! - A copyable label only; rendering lives in `Markdown::Table::Rule::Fn`.

/// One table column's alignment, as its delimiter cell states it.
#[derive(Clone, Copy)]
pub enum TableAlign {

	/// No colon: left-aligned by default.
	Plain,

	/// A leading colon only.
	Left,

	/// A trailing colon only.
	Right,

	/// A colon at both ends.
	Center,
}
