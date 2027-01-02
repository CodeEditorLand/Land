//! # Hosted::Execution::BestEffort::Outcome::Outcome: the predictable degradation vocabulary
//!
//! ## Contract
//!
//! - `Outcome<T>` MUST have exactly six variants: `Delivered`, `Queued`,
//!   `Degraded`, `Skipped`, `Dropped` and `Failed`.
//! - `Delivered`, `Queued` and `Degraded` carry the produced value; `Degraded`
//!   also carries the fallback detail.
//! - `Skipped` and `Dropped` carry a reason; `Failed` carries the error detail
//!   and the number of attempts spent.
//! - `is_ok` MUST be true for `Delivered`, `Queued`, `Degraded` and `Skipped`
//!   (the value was produced, parked, substituted or intentionally not needed)
//!   and false for `Dropped` and `Failed` (the value was lost).
//! - `value` / `into_value` MUST return the value only for `Delivered`,
//!   `Queued` and `Degraded`; `detail` MUST return the fallback, reason or
//!   error text when the variant carries one.
//!
//! ## Limits
//!
//! - A value type only; it records what happened, not why the caller chose a
//!   policy.

/// The predictable outcome of one best-effort operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
	/// The work completed and produced its value.
	Delivered { value: T },

	/// The work was accepted and parked for asynchronous delivery.
	Queued { value: T },

	/// The work was accepted through a documented fallback instead of the
	/// primary route; `fallback` names that route.
	Degraded { value: T, fallback: String },

	/// The work was intentionally not attempted.
	Skipped { reason: String },

	/// The work was evicted or refused by a bounded capacity.
	Dropped { reason: String },

	/// The work failed after `attempts` attempts.
	Failed { error: String, attempts: u32 },
}

impl<T> Outcome<T> {
	/// Build a `Delivered` outcome.
	pub fn delivered(value: T) -> Self { Self::Delivered { value } }

	/// Build a `Queued` outcome.
	pub fn queued(value: T) -> Self { Self::Queued { value } }

	/// Build a `Degraded` outcome with the fallback detail.
	pub fn degraded(value: T, fallback: impl Into<String>) -> Self {
		Self::Degraded { value, fallback: fallback.into() }
	}

	/// Build a `Skipped` outcome with the reason.
	pub fn skipped(reason: impl Into<String>) -> Self {
		Self::Skipped { reason: reason.into() }
	}

	/// Build a `Dropped` outcome with the bounded-overflow reason.
	pub fn dropped(reason: impl Into<String>) -> Self {
		Self::Dropped { reason: reason.into() }
	}

	/// Build a `Failed` outcome with the error detail and attempts spent.
	pub fn failed(error: impl Into<String>, attempts: u32) -> Self {
		Self::Failed { error: error.into(), attempts }
	}

	/// The category of this outcome for counters and labels.
	pub fn kind(&self) -> super::OutcomeKind::OutcomeKind {
		match self {
			Self::Delivered { .. } => super::OutcomeKind::OutcomeKind::Delivered,

			Self::Queued { .. } => super::OutcomeKind::OutcomeKind::Queued,

			Self::Degraded { .. } => super::OutcomeKind::OutcomeKind::Degraded,

			Self::Skipped { .. } => super::OutcomeKind::OutcomeKind::Skipped,

			Self::Dropped { .. } => super::OutcomeKind::OutcomeKind::Dropped,

			Self::Failed { .. } => super::OutcomeKind::OutcomeKind::Failed,
		}
	}

	/// Whether the outcome is a non-loss result: `Delivered`, `Queued`,
	/// `Degraded` or `Skipped`.
	pub fn is_ok(&self) -> bool {
		matches!(
			self,
			Self::Delivered { .. }
				| Self::Queued { .. }
				| Self::Degraded { .. }
				| Self::Skipped { .. }
		)
	}

	/// Whether the work completed with its value (`Delivered` only).
	pub fn is_delivered(&self) -> bool {
		matches!(self, Self::Delivered { .. })
	}

	/// Whether the work failed (`Failed` only).
	pub fn is_failed(&self) -> bool { matches!(self, Self::Failed { .. }) }

	/// Borrow the produced value, if this outcome carries one.
	pub fn value(&self) -> Option<&T> {
		match self {
			Self::Delivered { value }
			| Self::Queued { value }
			| Self::Degraded { value, .. } => Some(value),

			_ => None,
		}
	}

	/// Take the produced value, if this outcome carries one.
	pub fn into_value(self) -> Option<T> {
		match self {
			Self::Delivered { value }
			| Self::Queued { value }
			| Self::Degraded { value, .. } => Some(value),

			_ => None,
		}
	}

	/// The fallback detail, skip reason, drop reason or error text, if any.
	pub fn detail(&self) -> Option<&str> {
		match self {
			Self::Degraded { fallback, .. } => Some(fallback.as_str()),

			Self::Skipped { reason } => Some(reason.as_str()),

			Self::Dropped { reason } => Some(reason.as_str()),

			Self::Failed { error, .. } => Some(error.as_str()),

			Self::Delivered { .. } | Self::Queued { .. } => None,
		}
	}

	/// The attempt count carried by a `Failed` outcome.
	pub fn failed_attempts(&self) -> Option<u32> {
		match self {
			Self::Failed { attempts, .. } => Some(*attempts),

			_ => None,
		}
	}
}
