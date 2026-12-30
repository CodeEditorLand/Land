//! # Reactor::Coverage::Confidence: how sure a rule or fallback is
//!
//! ## Contract
//!
//! - `Certain` MUST rank highest, then `Probable`, then `Speculative`.
//! - `as_str` MUST return a stable label (`"Certain"`, `"Probable"`,
//!   `"Speculative"`).
//!
//! ## Limits
//!
//! - Confidence is descriptive metadata only; it never changes rule priority.

/// How sure a rule or fallback is about its route.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Confidence {

	/// The route is derived from an authoritative table or explicit policy.
	#[default]
	Certain,

	/// The route follows from a strong heuristic.
	Probable,

	/// The route is a best-effort guess.
	Speculative,
}

impl Confidence {

	/// A stable label for logs and reports.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Certain => "Certain",

			Self::Probable => "Probable",

			Self::Speculative => "Speculative",
		}
	}

	/// A numeric rank where `Certain` is highest.
	pub fn rank(&self) -> u8 {
		match self {
			Self::Certain => 2,

			Self::Probable => 1,

			Self::Speculative => 0,
		}
	}
}
