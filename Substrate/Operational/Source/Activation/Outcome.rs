//! # Operational::Activation::Outcome: the outcome of one invocation
//!
//! ## Contract
//!
//! - `Enum` MUST be the outcome of one invocation: `Completed`, `Refused`,
//!   `Failed`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Name`, `Parse` and `All` live in child modules.

pub mod All;

pub mod Name;

pub mod Parse;

/// The outcome of one invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {
	/// The invocation completed.
	Completed,

	/// The invocation was refused by a guard or capability.
	Refused,

	/// The invocation failed.
	Failed,
}
