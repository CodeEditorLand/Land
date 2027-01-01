//! # Reactor::Capability::CapabilitySet::Is_Empty: empty-set query
//!
//! ## Contract
//!
//! - `is_empty() -> bool` MUST return whether the set holds no ids.
//!
//! ## Limits
//!
//! - An empty set is valid and means nothing is available.

impl super::CapabilitySet {

	/// Return whether the set holds no capability ids.
	pub fn is_empty(&self) -> bool { self.ids.is_empty() }
}
