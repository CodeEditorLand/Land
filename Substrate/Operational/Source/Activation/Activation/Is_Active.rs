//! # Operational::Activation::Activation::Is_Active: whether active
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> bool` MUST report whether the activation is currently
//!   active.
//!
//! ## Limits
//!
//! - Compares the state with `Active` only.

/// Whether the activation is currently active.
pub fn Fn(Activation:&super::Struct) -> bool {

	Activation.Body.State == super::super::State::ActivationStateEnum::Active
}
