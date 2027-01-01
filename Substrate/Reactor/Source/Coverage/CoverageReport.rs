//! # Reactor::Coverage::CoverageReport: covered-by-route totals and missing methods
//!
//! ## Contract
//!
//! - `counts` MUST hold the per-route totals for the reported samples.
//! - `missing` MUST list the methods whose final decision was `Unavailable`, in
//!   sample order.
//! - `gap_count()` MUST equal `counts.unavailable` and `missing.len()`.
//! - `total()` MUST equal the number of samples, `covered()` MUST equal
//!   `total() - gap_count()` and `is_complete()` MUST be true only when
//!   `gap_count()` is zero.
//!
//! ## Limits
//!
//! - Reports are computed over supplied samples, not over live traffic.

/// A coverage summary: per-route totals and the missing methods.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoverageReport {
	/// Per-route totals.
	pub counts: RouteCounts,

	/// Methods whose final decision was `Unavailable`, in sample order.
	pub missing: Vec<String>,
}

impl CoverageReport {
	/// Build a report from counts and missing method names.
	pub fn new(counts: RouteCounts, missing: Vec<String>) -> Self {
		Self { counts, missing }
	}

	/// The per-route totals.
	pub fn counts(&self) -> RouteCounts { self.counts }

	/// The number of reported samples.
	pub fn total(&self) -> Carrier::ContainerCount { self.counts.total() }

	/// Samples covered by a non-`Unavailable` route.
	pub fn covered(&self) -> Carrier::ContainerCount { self.counts.covered() }

	/// The number of samples routed to `decision`.
	pub fn count(&self, decision: Decision) -> Carrier::ContainerCount {
		self.counts.count(decision)
	}

	/// Methods whose final decision was `Unavailable`.
	pub fn missing(&self) -> &[String] { &self.missing }

	/// The number of unavailable samples.
	pub fn gap_count(&self) -> Carrier::ContainerCount {
		self.counts.unavailable
	}

	/// Whether no sample was unavailable.
	pub fn is_complete(&self) -> bool {
		self.gap_count() == Carrier::ContainerCount::Zero()
	}
}

use super::{Decision, RouteCounts};
