//! # Reactor::Capability::Plan::Len: count planned requirements
//!
//! ## Contract
//!
//! - `len(&self) -> usize` MUST return the number of planned requirements.
//!
//! ## Limits
//!
//! - One requirement per distinct capability.

impl super::Plan {

	/// Return the number of planned requirements.
	pub fn len(&self) -> usize { self.resolutions.len() }
}
