//! # Operational::Activation::Reason::Name: the reason's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationReason) -> &'static str` MUST return the declared lowercase
//!   name.
//!
//! ## Limits
//!
//! - Derived from `ActivationReason::As_Str`.

/// The variant's declared literal.
pub fn Fn(Reason: &super::ActivationReason) -> &'static str {
	(*Reason).As_Str()
}
