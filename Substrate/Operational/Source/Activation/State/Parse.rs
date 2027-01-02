//! # Operational::Activation::State::Parse: parse a state name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationStateEnum>` MUST parse the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`; derived from `ActivationStateEnum::From_Str`.

/// Parse the variant from its declared literal.
pub fn Fn(Name: &str) -> Option<super::ActivationStateEnum> {
	super::ActivationStateEnum::From_Str(Name)
}
