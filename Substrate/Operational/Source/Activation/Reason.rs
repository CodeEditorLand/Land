//! # Operational::Activation::Reason: why an activation happened
//!
//! ## Contract
//!
//! - `Enum` MUST be why an activation happened (or did not): `Requested`,
//!   `Cued`, `Allowed`, `Blocked`, `Excluded`, `Reused`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Name`, `Parse` and `All` live in child modules.

pub mod All;

pub mod Name;

pub mod Parse;

/// Why an activation happened (or did not).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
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
