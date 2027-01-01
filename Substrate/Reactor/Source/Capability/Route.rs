//! # Reactor::Capability::Route: route chosen for one requirement
//!
//! ## Contract
//!
//! - `Route::Native` MUST be selected only when the required capability is
//!   available.
//! - `Route::Legacy`, `Route::Degraded` and `Route::Unavailable` MUST be
//!   selected for a missing capability according to its declared `Fallback`.
//! - `Route::Resolve(available, fallback)` MUST implement exactly that mapping.
//!
//! ## Limits
//!
//! - A route is a decision only; it carries no handler or error message.

#[path = "Route/Resolve.rs"]
pub mod Resolve;

/// The execution route a plan selects for one capability requirement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {

	/// The capability is available; run the native implementation.
	Native,

	/// The capability is missing; hand the operation to the legacy path.
	Legacy,

	/// The capability is missing; run the declared degraded alternative.
	Degraded,

	/// The capability is missing; return a structured unavailable result.
	Unavailable,
}
