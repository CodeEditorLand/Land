//! # Operational::Activation::State::Parse: parse a state name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationStateEnum>` MUST parse the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

/// Parse the variant from its declared literal.
pub fn Fn(Name: &str) -> Option<super::ActivationStateEnum> {
	match Name {
		"idle" => Some(super::ActivationStateEnum::Idle),

		"ready" => Some(super::ActivationStateEnum::Ready),

		"active" => Some(super::ActivationStateEnum::Active),

		"suspended" => Some(super::ActivationStateEnum::Suspended),

		"stopped" => Some(super::ActivationStateEnum::Stopped),

		"failed" => Some(super::ActivationStateEnum::Failed),

		_ => None,
	}
}
