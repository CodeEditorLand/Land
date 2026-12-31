//! # Operational::Activation::State::All: every state
//!
//! ## Contract
//!
//! - `All() -> [Self; 6]` MUST return every state.
//!
//! ## Limits
//!
//! - Six states only.

impl super::ActivationStateEnum {
	/// Every state.
	pub fn All() -> [Self; 6] {
		[
			Self::Idle,
			Self::Ready,
			Self::Active,
			Self::Suspended,
			Self::Stopped,
			Self::Failed,
		]
	}
}
