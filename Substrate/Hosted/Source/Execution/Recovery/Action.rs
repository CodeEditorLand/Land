//! # Hosted::Execution::Recovery::Action: the closed recovery-action vocabulary
//!
//! ## Contract
//!
//! - `Action` MUST have exactly six variants: `Retry`, `Fallback`, `Degrade`,
//!   `Refuse`, `Report` and `Fatal`, in declaration order.
//! - `as_str` MUST return the lowercase label of the variant; `index` MUST
//!   return its position in `ALL`; `is_retry` MUST be true only for `Retry`.
//!
//! ## Limits
//!
//! - A label only; the policy row decides which action applies to a failure.

/// The recovery action chosen for a failed operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {

	/// Try the operation again under the policy budget.
	Retry,

	/// Use the policy's documented fallback route instead.
	Fallback,

	/// Continue with a reduced result and report the degradation.
	Degrade,

	/// Refuse the operation without a retry or fallback.
	Refuse,

	/// Report the failure to the caller or diagnostic sink and stop.
	Report,

	/// Treat the failure as fatal for the owning operation or process.
	Fatal,
}

impl Action {

	/// Every action in declaration order.
	pub const ALL:[Self; 6] = [
		Self::Retry,

		Self::Fallback,

		Self::Degrade,

		Self::Refuse,

		Self::Report,

		Self::Fatal,
	];

	/// The lowercase label of this action.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Retry => "retry",

			Self::Fallback => "fallback",

			Self::Degrade => "degrade",

			Self::Refuse => "refuse",

			Self::Report => "report",

			Self::Fatal => "fatal",
		}
	}

	/// The position of this action in `ALL`.
	pub const fn index(self) -> usize {
		match self {
			Self::Retry => 0,

			Self::Fallback => 1,

			Self::Degrade => 2,

			Self::Refuse => 3,

			Self::Report => 4,

			Self::Fatal => 5,
		}
	}

	/// Whether this action starts another attempt.
	pub const fn is_retry(self) -> bool { matches!(self, Self::Retry) }
}

impl std::fmt::Display for Action {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.as_str())
	}
}
