//! # Hosted::Execution::BestEffort::OutcomeKind: the unit category of an outcome
//!
//! ## Contract
//!
//! - `OutcomeKind` MUST have one unit variant per `Outcome` variant, in the
//!   order `Delivered`, `Queued`, `Degraded`, `Skipped`, `Dropped`, `Failed`.
//! - `as_str` MUST return the lowercase label of the variant; `index` MUST
//!   return its position in `ALL`.
//!
//! ## Limits
//!
//! - A label only; it carries no value or detail.

/// The unit category of an [`Outcome`](super::Outcome).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutcomeKind {

	/// The work completed.
	Delivered,

	/// The work was parked for asynchronous delivery.
	Queued,

	/// The work was accepted through a fallback.
	Degraded,

	/// The work was intentionally not attempted.
	Skipped,

	/// The work was evicted or refused by a bounded capacity.
	Dropped,

	/// The work failed.
	Failed,
}

impl OutcomeKind {

	/// Every kind in declaration order.
	pub const ALL:[Self; 6] = [
		Self::Delivered,

		Self::Queued,

		Self::Degraded,

		Self::Skipped,

		Self::Dropped,

		Self::Failed,
	];

	/// The lowercase label of this kind.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Delivered => "delivered",

			Self::Queued => "queued",

			Self::Degraded => "degraded",

			Self::Skipped => "skipped",

			Self::Dropped => "dropped",

			Self::Failed => "failed",
		}
	}

	/// The position of this kind in `ALL`.
	pub const fn index(self) -> usize {
		match self {
			Self::Delivered => 0,

			Self::Queued => 1,

			Self::Degraded => 2,

			Self::Skipped => 3,

			Self::Dropped => 4,

			Self::Failed => 5,
		}
	}
}

impl std::fmt::Display for OutcomeKind {

	fn fmt(&self, formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.write_str(self.as_str())
	}
}
