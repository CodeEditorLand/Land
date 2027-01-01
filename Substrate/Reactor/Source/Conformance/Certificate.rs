//! # Reactor::Conformance::Certificate: earned fidelity for one endpoint family

use crate::Routing::Fidelity;
use super::OracleKind;

/// Fidelity evidence aggregated for one `(endpoint, family)` pair, identified
/// ASCII case-insensitively.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
	/// Canonical endpoint the certificate covers: the `Endpoint::name` of one
	/// `crate::Routing::Endpoint` (`Reactor::Routing::Endpoint`), or a
	/// descriptor identity when the checks cover a schema descriptor.
	pub endpoint: String,

	/// Domain family the checks belong to.
	pub family: String,

	/// Contributing suite names, sorted and deduplicated, joined with `", "`.
	pub suite: String,

	/// `Behavioural` when at least one contributing suite is behavioural,
	/// otherwise `Structural`.
	pub oracle: OracleKind,

	/// Number of checks aggregated.
	pub checks: usize,

	/// Number of passing checks.
	pub passed: usize,

	/// Number of failing checks.
	pub failed: usize,

	/// Number of checks with no oracle.
	pub unsupported: usize,

	/// Number of checks with no implementation or route.
	pub gaps: usize,
}

impl Certificate {
	/// Whether this certificate earns `Exact`: it has at least one check,
	/// every check passed, and at least one contributing suite is
	/// behavioural.
	pub fn is_exact(&self) -> bool {
		self.oracle.can_certify_exact()
			&& self.checks > 0
			&& self.passed == self.checks
			&& self.failed == 0
			&& self.unsupported == 0
			&& self.gaps == 0
	}

	/// Whether any contributing suite was behavioural.
	pub fn is_behavioural(&self) -> bool { self.oracle.can_certify_exact() }

	/// Total checks aggregated.
	pub fn len(&self) -> usize { self.checks }

	/// Whether no checks were aggregated.
	pub fn is_empty(&self) -> bool { self.checks == 0 }

	/// Fidelity earned by this certificate: `Exact` only when exact,
	/// `Unverified` for everything else. `Equivalent` is never granted
	/// without proof.
	pub fn fidelity(&self) -> Fidelity {
		if self.is_exact() { Fidelity::Exact } else { Fidelity::Unverified }
	}
}
