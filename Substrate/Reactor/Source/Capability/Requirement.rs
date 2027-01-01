//! # Reactor::Capability::Requirement: one required capability and its fallback policy
//!
//! ## Contract
//!
//! - `Requirement { capability, fallback }` MUST pair the required capability
//!   with the policy to apply when that capability is unavailable.
//! - `new(capability, fallback)` and the `Legacy`, `Degraded` and `Unavailable`
//!   constructors MUST build the matching requirement.
//!
//! ## Limits
//!
//! - A requirement names one capability only; a consumer that needs several
//!   capabilities declares several requirements.

#[path = "Requirement/Degraded.rs"]
pub mod Degraded;

#[path = "Requirement/Legacy.rs"]
pub mod Legacy;

#[path = "Requirement/New.rs"]
pub mod New;

#[path = "Requirement/Unavailable.rs"]
pub mod Unavailable;

/// One capability requirement and the fallback policy declared for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Requirement {
	/// Capability the implementation needs.
	pub capability: super::Capability,

	/// Policy applied when `capability` is absent from the plan's available
	/// set.
	pub fallback: super::Fallback,
}

impl From<(super::Capability, super::Fallback)> for Requirement {
	fn from(
		(capability, fallback): (super::Capability, super::Fallback),
	) -> Self {
		Self { capability, fallback }
	}
}
