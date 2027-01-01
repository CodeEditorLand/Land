//! # Operational::Activation::Reason: why an activation happened
//!
//! ## Contract
//!
//! - `ActivationReason` MUST be why an activation happened (or did not): `Requested`,
//!   `Cued`, `Allowed`, `Blocked`, `Excluded`, `Reused`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Name`, `Parse` and `All` live in child modules.

#[path = "Reason/All.rs"]
pub mod All;

#[path = "Reason/Name.rs"]
pub mod Name;

#[path = "Reason/Parse.rs"]
pub mod Parse;

/// Why an activation happened (or did not).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivationReason {

	/// A caller requested it.
	Requested,

	/// A cue selected it.
	Cued,

	/// A guard allowed it.
	Allowed,

	/// A guard blocked it.
	Blocked,

	/// The capability was excluded by configuration.
	Excluded,

	/// An existing activation was reused.
	Reused,
}
