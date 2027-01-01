//! # Reactor::Routing::EndpointStats: bounded per-endpoint observation counters

use super::Fidelity;

/// Counters retained for one observed endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointStats {
	/// Total observations for this endpoint while retained.
	pub observations: u64,

	/// Normally completed observations.
	pub delivered: u64,

	/// Observations completed through a degraded path.
	pub degraded: u64,

	/// Failed observations.
	pub failed: u64,

	/// Observations with no acceptable route.
	pub gaps: u64,

	/// Highest fidelity observed for this endpoint.
	pub best_fidelity: Fidelity,
}

impl Default for EndpointStats {
	fn default() -> Self {
		Self {
			observations: 0,

			delivered: 0,

			degraded: 0,

			failed: 0,

			gaps: 0,

			best_fidelity: Fidelity::Incompatible,
		}
	}
}
