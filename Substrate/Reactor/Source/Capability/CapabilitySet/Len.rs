//! # Reactor::Capability::CapabilitySet::Len: count available capabilities
//!
//! ## Contract
//!
//! - `len() -> usize` MUST return the number of available capability ids.
//!
//! ## Limits
//!
//! - Counts ids, not implementations.

impl super::CapabilitySet {

	/// Return the number of available capability ids.
	pub fn len(&self) -> usize { self.ids.len() }
}
