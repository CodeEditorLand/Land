//! # Reactor::Capability::Plan::Resolutions: borrow every planned resolution
//!
//! ## Contract
//!
//! - `resolutions(&self) -> &[Resolution]` MUST return every resolution in
//!   ascending capability order without allocating.
//!
//! ## Limits
//!
//! - The slice borrows the plan and is immutable.

impl super::Plan {

	/// Return every resolution in ascending capability order.
	pub fn resolutions(&self) -> &[super::super::Resolution] {
		&self.resolutions
	}
}
