//! # Reactor::Conformance::Suite: a named group of checks and its oracle kind

use super::{Check, OracleKind};

/// A named group of conformance checks for one family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suite {
	/// Suite name, unique within a report.
	pub name: String,

	/// Domain family the suite covers.
	pub family: String,

	/// Whether the suite's checks can certify behaviour.
	pub oracle: OracleKind,

	/// Checks in execution order.
	pub checks: Vec<Check>,
}

impl Suite {
	/// Build a behavioural suite; mark routing or schema invariants with
	/// `.structural()`.
	pub fn new(
		name: impl Into<String>,

		family: impl Into<String>,

		checks: Vec<Check>,
	) -> Self {
		Self {
			name: name.into(),

			family: family.into(),

			oracle: OracleKind::Behavioural,

			checks,
		}
	}

	/// Mark this suite as structural: its checks can block `Exact` but can
	/// never grant it.
	pub fn structural(mut self) -> Self {
		self.oracle = OracleKind::Structural;

		self
	}

	/// Mark this suite as behavioural.
	pub fn behavioural(mut self) -> Self {
		self.oracle = OracleKind::Behavioural;

		self
	}

	/// Set the suite's oracle kind explicitly.
	pub fn with_oracle(mut self, oracle: OracleKind) -> Self {
		self.oracle = oracle;

		self
	}

	/// The suite's oracle kind.
	pub fn oracle(&self) -> OracleKind { self.oracle }

	/// Whether the suite's checks are structural invariants.
	pub fn is_structural(&self) -> bool {
		self.oracle == OracleKind::Structural
	}

	/// Whether the suite's checks are behavioural evidence.
	pub fn is_behavioural(&self) -> bool {
		self.oracle == OracleKind::Behavioural
	}

	/// Number of checks in the suite.
	pub fn len(&self) -> usize { self.checks.len() }

	/// Whether the suite has no checks.
	pub fn is_empty(&self) -> bool { self.checks.is_empty() }

	/// Checks in execution order.
	pub fn checks(&self) -> &[Check] { &self.checks }

	/// Number of passing checks.
	pub fn passed(&self) -> usize {
		self.checks.iter().filter(|check| check.is_passed()).count()
	}

	/// Number of failing checks.
	pub fn failed(&self) -> usize {
		self.checks.iter().filter(|check| check.is_failed()).count()
	}

	/// Number of checks with no oracle.
	pub fn unsupported(&self) -> usize {
		self.checks.iter().filter(|check| check.is_unsupported()).count()
	}

	/// Number of checks with no implementation or route.
	pub fn gaps(&self) -> usize {
		self.checks.iter().filter(|check| check.is_gap()).count()
	}

	/// Whether the suite has at least one check and every check passed,
	/// regardless of oracle kind.
	pub fn is_exact(&self) -> bool {
		!self.checks.is_empty() && self.passed() == self.checks.len()
	}

	/// Whether this suite, as a behavioural suite, certifies every check it
	/// ran. Structural suites always return false here.
	pub fn certifies(&self) -> bool {
		self.oracle.can_certify_exact() && self.is_exact()
	}
}
