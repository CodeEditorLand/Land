//! # Reactor::Capability::Coverage: diagnostic summary of a plan
//!
//! ## Contract
//!
//! - `total` MUST equal the number of planned requirements.
//! - `available` MUST count `Route::Native` resolutions.
//! - `missing` MUST equal `total - available`.
//! - `legacy`, `degraded` and `unavailable` MUST count the matching non-native
//!   routes; `fallback` MUST equal `legacy + degraded`.
//! - `missing_capabilities` MUST list every non-native capability id in
//!   ascending order (the plan is already sorted and duplicate-free).
//!
//! ## Limits
//!
//! - Counts are by requirement (one per capability), not by wire or call.

#[path = "Coverage/Is_Complete.rs"]
pub mod Is_Complete;

/// Diagnostic coverage summary for an assembled plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {

	/// Number of planned requirements.
	pub total:usize,

	/// Requirements resolved to `Route::Native`.
	pub available:usize,

	/// Requirements whose capability is absent (`total - available`).
	pub missing:usize,

	/// Missing requirements with a declared alternative (`legacy + degraded`).
	pub fallback:usize,

	/// Missing requirements resolved to `Route::Legacy`.
	pub legacy:usize,

	/// Missing requirements resolved to `Route::Degraded`.
	pub degraded:usize,

	/// Missing requirements resolved to `Route::Unavailable`.
	pub unavailable:usize,

	/// Capability ids that resolved to a non-native route, sorted ascending.
	pub missing_capabilities:Vec<super::Capability>,
}
