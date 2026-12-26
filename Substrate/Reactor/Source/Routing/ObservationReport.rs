//! # Reactor::Routing::ObservationReport: snapshot of observed runtime routing

use super::SurfaceStats;

/// Aggregated runtime observations, sorted by surface name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObservationReport {

	/// Cumulative observations recorded, including evicted surfaces.
	pub total:u64,

	/// Normally delivered observations.
	pub delivered:u64,

	/// Observations completed through a degraded path.
	pub degraded:u64,

	/// Failed observations.
	pub failed:u64,

	/// Observations with no acceptable route.
	pub gaps:u64,

	/// Retained surfaces evicted because the ledger reached capacity.
	pub evicted:u64,

	/// Retained per-surface counters, sorted by surface name.
	pub surfaces:Vec<(String, SurfaceStats)>,
}

impl ObservationReport {

	/// Number of retained surfaces.
	pub fn len(&self) -> usize { self.surfaces.len() }

	/// Whether no surface is retained.
	pub fn is_empty(&self) -> bool { self.surfaces.is_empty() }

	/// Number of retained surfaces observed with parity fidelity.
	pub fn parity_surfaces(&self) -> usize {
		self.surfaces
			.iter()
			.filter(|(_, stats)| stats.best_fidelity.counts_as_parity())
			.count()
	}
}
