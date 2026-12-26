//! # Reactor::Capability::CapabilitySet::Insert: add one available capability
//!
//! ## Contract
//!
//! - `insert(capability) -> bool` MUST insert in sorted order, ignore a
//!   duplicate, and return `true` only when the capability was newly added.
//!
//! ## Limits
//!
//! - `O(n)` because the sorted `Vec` shifts on insert.

impl super::CapabilitySet {

	/// Insert `capability`; return `true` only when it was not already present.
	pub fn insert(&mut self, capability:super::super::Capability) -> bool {
		match self.ids.binary_search(&capability) {
			Ok(_) => false,

			Err(index) => {
				self.ids.insert(index, capability);

				true
			},
		}
	}
}
