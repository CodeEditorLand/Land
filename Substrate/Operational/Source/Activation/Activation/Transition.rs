//! # Operational::Activation::Activation::Transition: move to a new state
//!
//! ## Contract
//!
//! - `Transition(&mut self, <To>) -> Result<(), String>` MUST transition to a
//!   new state, refusing an illegal edge.
//!
//! ## Limits
//!
//! - The refusal names the cue and both states.

impl super::ActivationActivation {
	/// Transition to a new state, refusing an illegal edge.
	pub fn Transition(
		&mut self,

		To:super::super::State::ActivationStateEnum,
	) -> Result<(), String> {
		if !self.State.Can_Transition(To) {
			return Err(format!(
				"activation `{}` cannot move from `{:?}` to `{:?}`",
				self.Cue.Name, self.State, To
			));
		}

		self.State = To;

		Ok(())
	}
}
