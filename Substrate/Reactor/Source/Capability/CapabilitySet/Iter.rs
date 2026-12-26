//! # Reactor::Capability::CapabilitySet::Iter: iterate available ids in order
//!
//! ## Contract
//!
//! - `iter()` MUST yield every available capability id in ascending order.
//!
//! ## Limits
//!
//! - Borrows the set for the lifetime of the iterator.

impl super::CapabilitySet {

	/// Iterate available capability ids in ascending order.
	pub fn iter(&self) -> impl Iterator<Item = super::super::Capability> + '_ {
		self.ids.iter().copied()
	}
}
