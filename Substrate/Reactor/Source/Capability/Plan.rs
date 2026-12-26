//! # Reactor::Capability::Plan: deterministic feature plan assembled from requirements and availability
//!
//! ## Contract
//!
//! - `assemble(requirements, available)` MUST sort requirements by capability
//!   (keeping the first declared requirement for a duplicate capability),
//!   resolve each through `Route::Resolve`, and return an immutable plan.
//! - `resolve(capability)` MUST binary-search the sorted resolutions and return
//!   the chosen route, or `None` when the capability is not planned.
//! - `resolution(capability)` MUST return the full resolution, or `None`.
//! - `resolutions()` MUST expose the sorted resolutions read-only.
//! - `coverage()` MUST return the `Coverage` summary; `len()` and `is_empty()`
//!   MUST report the number of planned requirements.
//! - `Plan::default()` MUST be the empty plan.
//!
//! ## Limits
//!
//! - Assembly is `O(n log n)` once; queries are `O(log n)` and allocation-free.
//! - A capability absent from the plan resolves to `None`; consumers MUST NOT
//!   treat `None` as native.

#[path = "Plan/Assemble.rs"]
pub mod Assemble;

#[path = "Plan/Coverage.rs"]
pub mod Coverage;

#[path = "Plan/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "Plan/Len.rs"]
pub mod Len;

#[path = "Plan/Resolution.rs"]
pub mod Resolution;

#[path = "Plan/Resolutions.rs"]
pub mod Resolutions;

#[path = "Plan/Resolve.rs"]
pub mod Resolve;

/// An immutable, deterministically ordered feature plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {

	/// Resolutions sorted ascending by capability, one per capability.
	resolutions:Vec<super::Resolution>,
}
