//! # Reactor::Capability::CapabilitySet::Contains: membership query
//!
//! ## Contract
//!
//! - `contains(capability) -> bool` MUST return whether the capability is in
//!   the set, using binary search over the sorted ids.
//!
//! ## Limits
//!
//! - `O(log n)`; no allocation.

impl super::CapabilitySet {

	/// Return whether `capability` is in the available set.
	pub fn contains(&self, capability:super::super::Capability) -> bool {
		self.ids.binary_search(&capability).is_ok()
	}
}
