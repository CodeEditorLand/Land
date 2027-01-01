//! # Reactor::Routing::ObservationReport: snapshot of observed runtime routing

use super::EndpointStats;

/// Aggregated runtime observations, sorted by endpoint name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObservationReport {
	/// Cumulative observations recorded, including evicted endpoints.
	pub total: u64,

	/// Normally delivered observations.
	pub delivered: u64,

	/// Observations completed through a degraded path.
	pub degraded: u64,

	/// Failed observations.
	pub failed: u64,

	/// Observations with no acceptable route.
	pub gaps: u64,

	/// Retained endpoints evicted because the ledger reached capacity.
	pub evicted: u64,

	/// Retained per-endpoint counters, sorted by endpoint name.
	pub endpoints: Vec<(String, EndpointStats)>,
}

impl ObservationReport {
	/// Number of retained endpoints.
	pub fn len(&self) -> usize { self.endpoints.len() }

	/// Whether no endpoint is retained.
	pub fn is_empty(&self) -> bool { self.endpoints.is_empty() }

	/// Number of retained endpoints observed with parity fidelity.
	pub fn parity_endpoints(&self) -> usize {
		self.endpoints
			.iter()
			.filter(|(_, stats)| stats.best_fidelity.counts_as_parity())
			.count()
	}
}
