//! # Reactor::Capability::Plan::Resolution: look up the full resolution for a capability
//!
//! ## Contract
//!
//! - `resolution(capability) -> Option<&Resolution>` MUST binary-search the
//!   sorted resolutions and return the full resolution, or `None` when the
//!   capability is not planned.
//!
//! ## Limits
//!
//! - `O(log n)`; the returned reference borrows the plan.

impl super::Plan {
	/// Return the full resolution for `capability`, or `None` when unplanned.
	pub fn resolution(
		&self,

		capability: super::super::Capability,
	) -> Option<&super::super::Resolution> {
		self.resolutions
			.binary_search_by(|resolution| {
				resolution.capability.cmp(&capability)
			})
			.ok()
			.map(|index| &self.resolutions[index])
	}
}
