//! # Reactor::Routing::PlanReport: declared semantic coverage of a plan

/// Counts of endpoints by best resolved fidelity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanReport {
	/// Endpoints evaluated.
	pub total: usize,

	/// Endpoints resolved to an `Exact` route.
	pub exact: usize,

	/// Endpoints resolved to an `Equivalent` route.
	pub equivalent: usize,

	/// Endpoints resolved only to a `Degraded` route.
	pub degraded: usize,

	/// Endpoints resolved only to an `Unverified` route.
	pub unverified: usize,

	/// Endpoints with no acceptable route.
	pub gaps: usize,

	/// Names of gap endpoints in ascending order.
	pub gap_endpoints: Vec<&'static str>,
}

impl PlanReport {
	/// Endpoints covered by an exact or equivalent route.
	pub const fn parity(&self) -> usize { self.exact + self.equivalent }

	/// Whether every endpoint is exact or equivalent.
	pub const fn is_complete(&self) -> bool {
		self.gaps == 0 && self.degraded == 0 && self.unverified == 0
	}
}
