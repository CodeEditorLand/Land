//! # Operational::Activation::Outcome: the outcome of one invocation
//!
//! ## Contract
//!
//! - `ActivationOutcomeEnum` MUST be the outcome of one invocation: `Completed`, `Refused`,
//!   `Failed`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Name`, `Parse` and `All` live in child modules.

#[path = "Outcome/All.rs"]
pub mod All;

#[path = "Outcome/Name.rs"]
pub mod Name;

#[path = "Outcome/Parse.rs"]
pub mod Parse;

/// The outcome of one invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActivationOutcomeEnum {

	/// The invocation completed.
	Completed,

	/// The invocation was refused by a guard or capability.
	Refused,

	/// The invocation failed.
	Failed,
}
