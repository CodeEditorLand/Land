//! # Style::Keys::Entry: one `key: value` entry
//!
//! ## Contract
//!
//! - `Struct` records one `key: value` entry: its byte range in the source and
//!   its sort key.
//!
//! ## Limits
//!
//! - A plain value; the sort owns ordering.

/// One `key: value` entry: its byte range in the source and its sort key.
pub struct Struct {

	/// The first byte of the entry.
	pub Start:usize,

	/// The byte after the entry.
	pub End:usize,

	/// The key text the entry is sorted by.
	pub Key:String,
}
