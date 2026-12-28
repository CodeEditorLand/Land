//! # Reactor::Capability::CapabilitySet::As_Slice: borrow the sorted ids
//!
//! ## Contract
//!
//! - `as_slice(&self) -> &[Capability]` MUST return the available ids in
//!   ascending order without allocating.
//!
//! ## Limits
//!
//! - The slice borrows the set; it is valid until the set is mutated.

impl super::CapabilitySet {

	/// Borrow the available capability ids in ascending order.
	pub fn as_slice(&self) -> &[super::super::Capability] { &self.ids }
}
