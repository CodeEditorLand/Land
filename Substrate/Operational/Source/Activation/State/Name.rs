//! # Operational::Activation::State::Name: the state's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationStateEnum) -> &'static str` MUST return the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - Derived from `ActivationStateEnum::As_Str`.

/// The variant's declared literal.
pub fn Fn(State: &super::ActivationStateEnum) -> &'static str {
	(*State).As_Str()
}
