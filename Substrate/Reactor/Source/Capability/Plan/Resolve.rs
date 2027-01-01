//! # Reactor::Capability::Plan::Resolve: query the route chosen for one capability
//!
//! ## Contract
//!
//! - `resolve(capability) -> Option<Route>` MUST binary-search the sorted
//!   resolutions and return the chosen route, or `None` when the capability is
//!   not planned.
//!
//! ## Limits
//!
//! - `O(log n)` and allocation-free; `None` means "not planned", never
//!   "native".

impl super::Plan {

	/// Resolve `capability` to its route, or `None` when it is not planned.
	pub fn resolve(
		&self,

		capability:super::super::Capability,
	) -> Option<super::super::Route> {
		self.resolution(capability).map(|resolution| resolution.route)
	}
}
