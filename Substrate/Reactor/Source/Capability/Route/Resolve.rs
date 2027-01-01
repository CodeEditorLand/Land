//! # Reactor::Capability::Route::Resolve: choose a route for one requirement
//!
//! ## Contract
//!
//! - `Resolve(true, _)` MUST return `Route::Native`.
//! - `Resolve(false, Fallback::Legacy)` MUST return `Route::Legacy`.
//! - `Resolve(false, Fallback::Degraded)` MUST return `Route::Degraded`.
//! - `Resolve(false, Fallback::Unavailable)` MUST return `Route::Unavailable`.
//!
//! ## Limits
//!
//! - The decision depends only on availability and the declared policy.

impl super::Route {
	/// Resolve the route for one requirement.
	pub const fn Resolve(
		available: bool,

		fallback: super::super::Fallback,
	) -> Self {
		if available {
			return Self::Native;
		}

		match fallback {
			super::super::Fallback::Legacy => Self::Legacy,

			super::super::Fallback::Degraded => Self::Degraded,

			super::super::Fallback::Unavailable => Self::Unavailable,
		}
	}
}
