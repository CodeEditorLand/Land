//! # Hosted::Execution::Recovery::Retryability::Retryability: whether an operation class may retry
//!
//! ## Contract
//!
//! - `Retryability` MUST distinguish `Retryable` from `Permanent`.
//! - `as_str` MUST return the lowercase label of the variant.
//!
//! ## Limits
//!
//! - A class-level policy property; the per-failure decision belongs to
//!   `Failure_Class` and `Decide`.

// Whether an operation class permits automatic retries at all.
Carrier::Define_Closed_Enum!(
	Retryability,
	Labels = ["retryable", "permanent"],
	Retryable,
	Permanent
);

impl Retryability {
	/// The lowercase label of this retryability class.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Retryable => "retryable",

			Self::Permanent => "permanent",
		}
	}
}
