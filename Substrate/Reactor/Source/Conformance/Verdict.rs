//! # Reactor::Conformance::Verdict: outcome of one conformance check

/// Outcome of comparing one endpoint behaviour against its oracle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {

	/// The implementation matched the oracle.
	Passed,

	/// The implementation differed from the oracle; the detail names the
	/// expected and actual observations.
	Failed(String),

	/// No oracle is available for this check yet.
	Unsupported(String),

	/// No implementation or route exists for this check.
	Gap(String),
}

impl Verdict {

	/// Whether the check passed.
	pub const fn is_passed(&self) -> bool { matches!(self, Self::Passed) }

	/// Whether the check failed against its oracle.
	pub const fn is_failed(&self) -> bool { matches!(self, Self::Failed(_)) }

	/// Whether no oracle is available for the check.
	pub const fn is_unsupported(&self) -> bool {
		matches!(self, Self::Unsupported(_))
	}

	/// Whether no implementation or route exists for the check.
	pub const fn is_gap(&self) -> bool { matches!(self, Self::Gap(_)) }

	/// Stable label for reports and diagnostics.
	pub const fn as_str(&self) -> &'static str {
		match self {
			Self::Passed => "Passed",

			Self::Failed(_) => "Failed",

			Self::Unsupported(_) => "Unsupported",

			Self::Gap(_) => "Gap",
		}
	}

	/// Detail attached to a non-passing verdict, if any.
	pub fn detail(&self) -> Option<&str> {
		match self {
			Self::Passed => None,

			Self::Failed(detail)

			| Self::Unsupported(detail)

			| Self::Gap(detail) => Some(detail.as_str()),
		}
	}
}
