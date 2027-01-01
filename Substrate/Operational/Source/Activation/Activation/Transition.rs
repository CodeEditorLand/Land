//! # Operational::Activation::Activation::Transition: move to a new state
//!
//! ## Contract
//!
//! - `Fn(&mut Struct, <To>) -> Result<(), String>` MUST transition to a new
//!   state, refusing an illegal edge.
//!
//! ## Limits
//!
//! - The refusal names the cue and both states.

/// Transition to a new state, refusing an illegal edge.
pub fn Fn(
	Activation: &mut super::Struct,

	To: super::super::State::ActivationStateEnum,
) -> Result<(), String> {
	if !super::super::State::Can_Transition::Fn(Activation.Body.State, To) {
		return Err(format!(
			"activation `{}` cannot move from `{:?}` to `{:?}`",
			Activation.Body.Cue.Body.Name, Activation.Body.State, To
		));
	}

	Activation.Body.State = To;

	Ok(())
}
