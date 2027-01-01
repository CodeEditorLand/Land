//! # Operational::Activation::Reason::Name: the reason's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationReason) -> &'static str` MUST return the declared lowercase
//!   name.
//!
//! ## Limits
//!
//! - One literal per variant.

/// The variant's declared literal.
pub fn Fn(Reason: &super::ActivationReason) -> &'static str {
	match Reason {
		super::ActivationReason::Requested => "requested",

		super::ActivationReason::Cued => "cued",

		super::ActivationReason::Allowed => "allowed",

		super::ActivationReason::Blocked => "blocked",

		super::ActivationReason::Excluded => "excluded",

		super::ActivationReason::Reused => "reused",
	}
}
