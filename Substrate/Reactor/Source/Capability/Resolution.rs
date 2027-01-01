//! # Reactor::Capability::Resolution: one requirement resolved against a capability set
//!
//! ## Contract
//!
//! - A resolution MUST carry the requirement's capability, its declared
//!   fallback policy and the route chosen by the plan.
//!
//! ## Limits
//!
//! - Resolutions are produced by `Plan::assemble` and exposed read-only through
//!   `Plan::resolutions()`.

/// One capability requirement with the route a plan selected for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Resolution {
	/// Capability the requirement names.
	pub capability: super::Capability,

	/// Fallback policy declared by the requirement.
	pub fallback: super::Fallback,

	/// Route selected for the capability set the plan was assembled with.
	pub route: super::Route,
}
