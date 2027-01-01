//! # Reactor::Coverage::Classification: the outcome of classifying one method
//!
//! ## Contract
//!
//! - `decision` MUST be the final route chosen.
//! - `requested` MUST be the decision the winning rule asked for first (or the
//!   policy fallback when no rule matched).
//! - `fell_back` MUST be true only when `decision` differs from `requested`
//!   because an implementation was missing or the chain was exhausted.
//! - `reason` and `confidence` MUST come from the winning rule, or from the
//!   policy fallback when no rule matched.
//!
//! ## Limits
//!
//! - A classification is a value only; it executes nothing.

/// The outcome of classifying one method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
	/// The final route chosen.
	pub decision: Decision,

	/// The route the winning rule or fallback asked for first.
	pub requested: Decision,

	/// Why the winning rule or fallback declares this route.
	pub reason: &'static str,

	/// How sure the winning rule or fallback is.
	pub confidence: Confidence,

	/// Whether an unavailable implementation forced a fallback decision.
	pub fell_back: bool,
}

impl Classification {
	/// A classification that used its requested decision directly.
	pub fn direct(
		decision: Decision,

		reason: &'static str,

		confidence: Confidence,
	) -> Self {
		Self {
			decision,

			requested: decision,

			reason,

			confidence,

			fell_back: false,
		}
	}

	/// A classification whose requested decision resolved to `decision`;
	/// `fell_back` is true only when the final decision differs from the
	/// requested one.
	pub fn fallback(
		requested: Decision,

		decision: Decision,

		reason: &'static str,

		confidence: Confidence,
	) -> Self {
		Self {
			decision,

			requested,

			reason,

			confidence,

			fell_back: requested != decision,
		}
	}

	/// The final route chosen.
	pub fn decision(&self) -> Decision { self.decision }

	/// The route asked for first.
	pub fn requested(&self) -> Decision { self.requested }

	/// Why the winning rule or fallback declares this route.
	pub fn reason(&self) -> &'static str { self.reason }

	/// How sure the winning rule or fallback is.
	pub fn confidence(&self) -> Confidence { self.confidence }

	/// Whether an unavailable implementation forced a fallback.
	pub fn fell_back(&self) -> bool { self.fell_back }

	/// Whether the final route is `Unavailable`.
	pub fn is_unavailable(&self) -> bool {
		self.decision == Decision::Unavailable
	}

	/// Whether the final route covers the method.
	pub fn is_covered(&self) -> bool { self.decision.is_covered() }
}

use super::{Confidence, Decision};
