//! # Operational::Activation::State::Parse: parse a state name
//!
//! ## Contract
//!
//! - `Parse(<Name>) -> Option<Self>` MUST parse the declared lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

impl super::ActivationStateEnum {
	/// Parse the variant from its declared literal.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"idle" => Some(Self::Idle),

			"ready" => Some(Self::Ready),

			"active" => Some(Self::Active),

			"suspended" => Some(Self::Suspended),

			"stopped" => Some(Self::Stopped),

			"failed" => Some(Self::Failed),

			_ => None,
		}
	}
}
