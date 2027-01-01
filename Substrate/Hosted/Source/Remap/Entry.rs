//! # Hosted::Remap::Entry: one keyed value entering or leaving a remap
//!
//! ## Contract
//!
//! - `Key` is the source key and `Value` is the payload; both are moved through
//!   the deterministic mechanisms.
//! - `New` is the only constructor needed; fields are public so callers can
//!   destructure an entry without a second accessor layer.
//!
//! ## Limits
//!
//! - No ordering, hashing, or validation of the payload is implied.

/// One keyed value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry<K, V> {
	/// The source key.
	pub Key: K,

	/// The value carried by the key.
	pub Value: V,
}

impl<K, V> Entry<K, V> {
	/// Builds one entry.
	pub fn New(Key: K, Value: V) -> Self { Self { Key, Value } }
}
