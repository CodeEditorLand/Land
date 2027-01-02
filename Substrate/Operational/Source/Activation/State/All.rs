//! # Operational::Activation::State::All: every state
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationStateEnum; ActivationStateEnum::ALL.len()]` MUST return
//!   every state.
//!
//! ## Limits
//!
//! - Six states only.

/// Every state.
pub fn Fn() -> [State; State::ALL.len()] {
	State::ALL.try_into().unwrap()
}

use super::ActivationStateEnum as State;
