//! # Style::Keys::Container: one object-like container
//!
//! ## Contract
//!
//! - `Struct` holds one object-like container's entries in source order.
//!
//! ## Limits
//!
//! - A plain value; the sort owns ordering.

/// One object-like container: its entries in source order.
pub struct Struct {

	/// The container's entries, in source order.
	pub Entries:Vec<super::Entry::Struct>,
}
