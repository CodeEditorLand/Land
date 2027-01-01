//! # Rail::Descriptor: capability gating modeled as Guard/Ability descriptors
//!
//! ## Contract
//!
//! - `Ability` names one capability path and the cfg flag derived from it:
//!   `Name` is the capability name and `Flag` the `land_cap_*` cfg flag.
//! - `Guard` is one parsed `when`/`unless` attribute: its `Ability` and whether
//!   it negates the flag (`Negate`).
//!
//! ## Limits
//!
//! - Pure compile-time descriptors; no runtime state. The canonical Carrier
//!   `GuardKind`/`Ability` rows model the same shape in
//!   `Substrate/Operational`; this proc-macro crate stays dependency-light and
//!   adds no Carrier dependency.

/// One named capability and the cfg flag derived from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ability {

	/// Capability name after `Capability/`.
	pub Name: String,

	/// Derived `land_cap_*` cfg flag.
	pub Flag: String,
}

/// One `when`/`unless` capability guard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Guard {

	/// The guarded ability.
	pub Ability: Ability,

	/// Whether the guard negates the flag (`unless`).
	pub Negate: bool,
}
