//! # Style::Keys::Entry: one `key: value` entry
//!
//! ## Contract
//!
//! - `KeysEntryRow` records one `key: value` entry: its byte range in the
//!   source, its sort key, and any same-line trailing comment.
//!
//! ## Limits
//!
//! - A plain value; the sort owns ordering.

/// One `key: value` entry: its byte range in the source, its sort key, and
/// any same-line trailing comment.
pub struct KeysEntryRow {
	/// The first byte of the entry, including any leading comment lines.
	pub Start: usize,

	/// The byte after the entry's value, before any comma or trailing comment.
	pub End: usize,

	/// The key text the entry is sorted by.
	pub Key: String,

	/// The byte range of a same-line trailing comment, when present.
	pub Comment: Option<(usize, usize)>,
}
