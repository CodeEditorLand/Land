//! # Operational::Activation::State::Can_Transition: legal state edges
//!
//! ## Contract
//!
//! - `Fn(<From>, <To>) -> bool` MUST report whether the transition from `From`
//!   to `To` is legal.
//!
//! ## Limits
//!
//! - A closed transition table.

/// Whether the transition from `From` to `To` is legal.
pub fn Fn(
	From: super::ActivationStateEnum,

	To: super::ActivationStateEnum,
) -> bool {
	match From {
		super::ActivationStateEnum::Idle => {
			matches!(
				To,
				super::ActivationStateEnum::Ready
					| super::ActivationStateEnum::Failed
			)
		},

		super::ActivationStateEnum::Ready => {
			matches!(
				To,
				super::ActivationStateEnum::Active
					| super::ActivationStateEnum::Stopped
					| super::ActivationStateEnum::Failed
			)
		},

		super::ActivationStateEnum::Active => {
			matches!(
				To,
				super::ActivationStateEnum::Suspended
					| super::ActivationStateEnum::Stopped
					| super::ActivationStateEnum::Failed
			)
		},

		super::ActivationStateEnum::Suspended => {
			matches!(
				To,
				super::ActivationStateEnum::Active
					| super::ActivationStateEnum::Stopped
					| super::ActivationStateEnum::Failed
			)
		},

		super::ActivationStateEnum::Stopped => {
			matches!(
				To,
				super::ActivationStateEnum::Idle
					| super::ActivationStateEnum::Ready
			)
		},

		super::ActivationStateEnum::Failed => {
			matches!(To, super::ActivationStateEnum::Idle)
		},
	}
}
