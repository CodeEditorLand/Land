//! # Hosted::Execution::Recovery::Outcome: the one owner of best-effort outcome decisions
//!
//! ## Contract
//!
//! - `Label(Kind)` MUST map `Delivered`/`Queued` to `"accepted"`, `Degraded` to
//!   `"degraded"`, `Dropped` to `"dropped"`, `Skipped` to `"skipped"` and
//!   `Failed` to `"error"`.
//! - `Describe(Submitted)` MUST return `None` for accepted outcomes
//!   (`Delivered`/`Queued`) and `"<detail> (kind=<kind>)"` for every other
//!   outcome, using `"notification not accepted"` when the outcome carries no
//!   detail.
//! - `Describe_Bounded(Submitted, Max_Detail_Bytes)` MUST behave like
//!   `Describe` but truncate the detail to at most `Max_Detail_Bytes` bytes at
//!   a UTF-8 character boundary before appending the kind suffix.
//! - `Describe_Clipped(Submitted, Max_Detail_Bytes)` MUST behave like
//!   `Describe_Bounded` but append a trailing `…` when the detail was
//!   truncated.
//! - `Failure_Detail(Submitted, Fallback)` MUST return `None` for accepted
//!   outcomes and the outcome detail (or `Fallback`) for every other outcome.
//! - `Classify(Kind)` MUST return `None` for accepted outcomes and the recovery
//!   failure class for every other outcome.
//!
//! ## Limits
//!
//! - Text and classification only; the outcome vocabulary itself belongs to
//!   `Hosted::Execution::BestEffort`.

use super::Failure_Class::Failure_Class;
use crate::Execution::BestEffort::{Outcome::Outcome, OutcomeKind::OutcomeKind};

/// The telemetry/ledger label for one best-effort outcome kind.
pub fn Label(Kind: OutcomeKind) -> &'static str {
	match Kind {
		OutcomeKind::Delivered | OutcomeKind::Queued => "accepted",

		OutcomeKind::Degraded => "degraded",

		OutcomeKind::Dropped => "dropped",

		OutcomeKind::Skipped => "skipped",

		OutcomeKind::Failed => "error",
	}
}

/// Describe a non-accepted best-effort notification outcome, or `None` when
/// the proactor accepted it.
pub fn Describe(Submitted: &Outcome<()>) -> Option<String> {
	match Submitted {
		Outcome::Delivered { .. } | Outcome::Queued { .. } => None,

		Other => {
			Some(Format_Detail(
				Other.detail().unwrap_or("notification not accepted"),
				Other.kind(),
			))
		},
	}
}

/// Bounded form of `Describe`: truncate the detail at a UTF-8 character
/// boundary to at most `Max_Detail_Bytes` bytes before appending the kind.
pub fn Describe_Bounded(
	Submitted: &Outcome<()>,

	Max_Detail_Bytes: usize,
) -> Option<String> {
	match Submitted {
		Outcome::Delivered { .. } | Outcome::Queued { .. } => None,

		Other => {
			let Detail = Other.detail().unwrap_or("notification not accepted");

			let mut End = Detail.len().min(Max_Detail_Bytes);

			while End > 0 && !Detail.is_char_boundary(End) {
				End -= 1;
			}

			Some(Format_Detail(&Detail[..End], Other.kind()))
		},
	}
}

/// Clipped form of `Describe`: truncate the detail at a UTF-8 character
/// boundary to at most `Max_Detail_Bytes` bytes and append `…` when anything
/// was removed before the kind suffix.
pub fn Describe_Clipped(
	Submitted: &Outcome<()>,

	Max_Detail_Bytes: usize,
) -> Option<String> {
	match Submitted {
		Outcome::Delivered { .. } | Outcome::Queued { .. } => None,

		Other => {
			let Detail = Other.detail().unwrap_or("notification not accepted");

			let mut End = Detail.len().min(Max_Detail_Bytes);

			while End > 0 && !Detail.is_char_boundary(End) {
				End -= 1;
			}

			let Body = if End < Detail.len() {
				format!("{}…", &Detail[..End])
			} else {
				Detail.to_string()
			};

			Some(Format_Detail(&Body, Other.kind()))
		},
	}
}

/// The error description for a non-accepted best-effort outcome, or `None`
/// when the proactor accepted it.
pub fn Failure_Detail<T>(
	Submitted: &Outcome<T>,

	Fallback: &str,
) -> Option<String> {
	match Submitted {
		Outcome::Delivered { .. } | Outcome::Queued { .. } => None,

		Other => Some(Other.detail().unwrap_or(Fallback).to_string()),
	}
}

/// Classify a best-effort outcome kind for recovery; accepted outcomes have
/// no failure.
pub fn Classify(Kind: OutcomeKind) -> Option<Failure_Class> {
	match Kind {
		OutcomeKind::Delivered | OutcomeKind::Queued => None,

		OutcomeKind::Degraded => Some(Failure_Class::Transient),

		OutcomeKind::Skipped => Some(Failure_Class::Permanent),

		OutcomeKind::Dropped => Some(Failure_Class::Overloaded),

		OutcomeKind::Failed => Some(Failure_Class::Internal),
	}
}

/// Format one detail with the outcome kind suffix.
fn Format_Detail(Detail: &str, Kind: OutcomeKind) -> String {
	format!("{} (kind={})", Detail, Kind)
}
