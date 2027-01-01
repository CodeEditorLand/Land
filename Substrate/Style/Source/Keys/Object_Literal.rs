//! # Style::Keys::Object_Literal: one object-like literal
//!
//! ## Contract
//!
//! - `KeysObject_Literal` holds one object-like literal's entries in source
//!   order.
//!
//! ## Limits
//!
//! - A plain value; the sort owns ordering. Named `Object_Literal` so it is not
//!   confused with the universal `Carrier::Container<Subject: Kind>` row.

/// One object-like literal: its entries in source order.
pub struct KeysObject_Literal {
	/// The literal's entries, in source order.
	pub Entries: Vec<super::Entry::KeysEntryRow>,
}
