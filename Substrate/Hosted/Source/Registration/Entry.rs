//! # Hosted::Registration::Entry: one accepted registration

/// One accepted registration in the broker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
	/// Family name.
	pub Family: String,

	/// Registered key.
	pub Key: Key,

	/// Owner that registered the key.
	pub Owner: String,

	/// Monotonic registration generation.
	pub Generation: u64,
}

use super::Key::Key;
