//! # Reactor::Routing::PlanReport: declared semantic coverage of a plan

/// Counts of surfaces by best resolved fidelity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanReport {

	/// Surfaces evaluated.
	pub total:usize,

	/// Surfaces resolved to an `Exact` route.
	pub exact:usize,

	/// Surfaces resolved to an `Equivalent` route.
	pub equivalent:usize,

	/// Surfaces resolved only to a `Degraded` route.
	pub degraded:usize,

	/// Surfaces resolved only to an `Unverified` route.
	pub unverified:usize,

	/// Surfaces with no acceptable route.
	pub gaps:usize,

	/// Names of gap surfaces in ascending order.
	pub gap_surfaces:Vec<&'static str>,
}

impl PlanReport {

	/// Surfaces covered by an exact or equivalent route.
	pub const fn parity(&self) -> usize { self.exact + self.equivalent }

	/// Whether every surface is exact or equivalent.
	pub const fn is_complete(&self) -> bool {
		self.gaps == 0 && self.degraded == 0 && self.unverified == 0
	}
}
