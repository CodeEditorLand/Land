//! # Reactor::Capability::Plan::Is_Empty: empty-plan query
//!
//! ## Contract
//!
//! - `is_empty(&self) -> bool` MUST return whether the plan holds no
//!   requirements.
//!
//! ## Limits
//!
//! - An empty plan resolves every capability to `None`.

impl super::Plan {

	/// Return whether the plan holds no requirements.
	pub fn is_empty(&self) -> bool { self.resolutions.is_empty() }
}
