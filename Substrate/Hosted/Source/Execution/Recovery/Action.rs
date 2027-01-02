//! # Hosted::Execution::Recovery::Action::Action: the closed recovery-action vocabulary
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

// The recovery action chosen for a failed operation.
Carrier::Define_Closed_Enum!(
	Action,
	Labels = ["retry", "fallback", "degrade", "refuse", "report", "fatal"],
	Retry,
	Fallback,
	Degrade,
	Refuse,
	Report,
	Fatal
);

impl Action {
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
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.as_str())
	}
}
