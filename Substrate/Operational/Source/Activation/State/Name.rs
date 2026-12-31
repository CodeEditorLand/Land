//! # Operational::Activation::State::Name: the state's lowercase name
//!
//! ## Contract
//!
//! - `Name(&self) -> &'static str` MUST return the declared lowercase name.
//!
//! ## Limits
//!
//! - One literal per variant.

impl super::ActivationStateEnum {
	/// The variant's declared literal.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::Idle => "idle",

			Self::Ready => "ready",

			Self::Active => "active",

			Self::Suspended => "suspended",

			Self::Stopped => "stopped",

			Self::Failed => "failed",
		}
	}
}
