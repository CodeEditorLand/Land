//! # Reactor::Capability::CapabilitySet::Remove: drop one available capability
//!
//! ## Contract
//!
//! - `remove(capability) -> bool` MUST remove a present capability and return
//!   `true`, or return `false` when it is absent.
//!
//! ## Limits
//!
//! - `O(n)` because the sorted `Vec` shifts on removal.

impl super::CapabilitySet {
	/// Remove `capability`; return `true` only when it was present.
	pub fn remove(&mut self, capability: super::super::Capability) -> bool {
		match self.ids.binary_search(&capability) {
			Ok(index) => {
				self.ids.remove(index);

				true
			},

			Err(_) => false,
		}
	}
}
