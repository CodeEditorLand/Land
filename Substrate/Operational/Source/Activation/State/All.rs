//! # Operational::Activation::State::All: every state
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationStateEnum; 6]` MUST return every state.
//!
//! ## Limits
//!
//! - Six states only.

/// Every state.
pub fn Fn() -> [super::ActivationStateEnum; 6] {

	[
		super::ActivationStateEnum::Idle,

		super::ActivationStateEnum::Ready,

		super::ActivationStateEnum::Active,

		super::ActivationStateEnum::Suspended,

		super::ActivationStateEnum::Stopped,

		super::ActivationStateEnum::Failed,
	]
}
