//! # Operational::Activation::State::Can_Transition: legal state edges
//!
//! ## Contract
//!
//! - `Can_Transition(self, <To>) -> bool` MUST report whether the transition
//!   from `self` to `To` is legal.
//!
//! ## Limits
//!
//! - A closed transition table.

impl super::ActivationStateEnum {
	/// Whether the transition from `self` to `To` is legal.
	pub fn Can_Transition(self, To:super::ActivationStateEnum) -> bool {
		match self {
			Self::Idle => matches!(To, Self::Ready | Self::Failed),

			Self::Ready => {
				matches!(To, Self::Active | Self::Stopped | Self::Failed)
			},

			Self::Active => {
				matches!(To, Self::Suspended | Self::Stopped | Self::Failed)
			},

			Self::Suspended => {
				matches!(To, Self::Active | Self::Stopped | Self::Failed)
			},

			Self::Stopped => matches!(To, Self::Idle | Self::Ready),

			Self::Failed => matches!(To, Self::Idle),
		}
	}
}
