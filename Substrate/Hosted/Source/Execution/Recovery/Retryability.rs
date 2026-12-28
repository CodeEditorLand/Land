//! # Hosted::Execution::Recovery::Retryability: whether an operation class may retry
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

/// Whether an operation class permits automatic retries at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Retryability {

	/// Transient failures may be retried under the policy budget.
	Retryable,

	/// Failures are never retried automatically.
	Permanent,
}

impl Retryability {

	/// Every retryability class in declaration order.
	pub const ALL:[Self; 2] = [Self::Retryable, Self::Permanent];

	/// The lowercase label of this retryability class.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Retryable => "retryable",

			Self::Permanent => "permanent",
		}
	}
}
