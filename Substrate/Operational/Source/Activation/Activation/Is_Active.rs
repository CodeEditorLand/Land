//! # Operational::Activation::Activation::Is_Active: whether active
//!
//! ## Contract
//!
//! - `Is_Active(&self) -> bool` MUST report whether the activation is currently
//!   active.
//!
//! ## Limits
//!
//! - Compares the state with `Active` only.

impl super::ActivationActivation {
	/// Whether the activation is currently active.
	pub fn Is_Active(&self) -> bool {
		self.State == super::super::State::ActivationStateEnum::Active
	}
}
