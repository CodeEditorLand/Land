//! # Reactor::Routing::Ledger: bounded, thread-safe routing observations
//!
//! ## Contract
//!
//! - `record` MUST count every observation in the cumulative global counters,
//!   even when the endpoint is not retained.
//! - A new endpoint MUST be retained in arrival order when capacity allows; at
//!   capacity it MUST evict the oldest retained endpoint and count one
//!   eviction; at zero capacity it MUST retain nothing and count the
//!   observation as evicted.
//! - Per-endpoint statistics MUST count observations by result kind and keep
//!   the highest fidelity ever observed while retained.
//! - `report` MUST return cumulative counters plus retained per-surface
//!   statistics sorted by endpoint name.
//!
//! ## Limits
//!
//! - In-process and non-durable; all counters saturate at `u64::MAX` instead of
//!   overflowing, and a poisoned lock is recovered.

use std::sync::Mutex;

use bbtree::unsync::BBTreeMap;

use super::{EndpointStats, Observation, ObservationReport, ResultKind};
use crate::Ring;

/// Mutable state protected by the ledger mutex.
struct State {
	/// Retained endpoint names oldest first.
	order: Ring<String>,

	/// Per-endpoint counters for retained names.
	entries: BBTreeMap<String, EndpointStats>,

	/// Cumulative observations.
	total: u64,

	/// Cumulative normally delivered observations.
	delivered: u64,

	/// Cumulative degraded observations.
	degraded: u64,

	/// Cumulative failed observations.
	failed: u64,

	/// Cumulative gap observations.
	gaps: u64,

	/// Cumulative evictions from the retained window.
	evicted: u64,
}

/// A bounded observation ledger keyed by endpoint name.
pub struct Ledger {
	/// Guarded bounded state.
	inner: Mutex<State>,
}

impl std::fmt::Debug for Ledger {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.debug_struct("Ledger").finish_non_exhaustive()
	}
}

impl Ledger {
	/// Build a ledger retaining at most `capacity` distinct endpoints.
	pub fn new(capacity: usize) -> Self {
		Self {
			inner: Mutex::new(State {
				order: Ring::new(capacity),
				entries: BBTreeMap::new(),
				total: 0,
				delivered: 0,
				degraded: 0,
				failed: 0,
				gaps: 0,
				evicted: 0,
			}),
		}
	}

	/// Lock state, recovering a poisoned guard through
	/// `Hosted::Poison::Recover::Fn`.
	fn lock(&self) -> std::sync::MutexGuard<'_, State> {
		self.inner.lock().unwrap_or_else(Hosted::Poison::Recover::Fn)
	}

	/// Fixed maximum number of retained endpoints.
	pub fn capacity(&self) -> usize { self.lock().order.capacity() }

	/// Number of retained endpoints.
	pub fn len(&self) -> usize { self.lock().entries.len() }

	/// Whether no endpoint is retained.
	pub fn is_empty(&self) -> bool { self.lock().entries.is_empty() }

	/// Cumulative observations recorded.
	pub fn total(&self) -> u64 { self.lock().total }

	/// Cumulative evictions.
	pub fn evicted(&self) -> u64 { self.lock().evicted }

	/// Record one observation.
	pub fn record(&self, observation: &Observation) {
		let mut state = self.lock();

		state.total = state.total.saturating_add(1);

		match observation.result {
			ResultKind::Delivered => {
				state.delivered = state.delivered.saturating_add(1);
			},

			ResultKind::Degraded => {
				state.degraded = state.degraded.saturating_add(1);
			},

			ResultKind::Failed => {
				state.failed = state.failed.saturating_add(1);
			},

			ResultKind::Gap => {
				state.gaps = state.gaps.saturating_add(1);
			},
		}

		if !state.entries.contains_key(&observation.endpoint) {
			if state.order.capacity() == 0 {
				state.evicted = state.evicted.saturating_add(1);

				return;
			}

			if state.order.len() >= state.order.capacity() {
				if let Some(evicted) =
					state.order.push(observation.endpoint.clone())
				{
					state.entries.remove(&evicted);

					state.evicted = state.evicted.saturating_add(1);
				}
			} else {
				state.order.push(observation.endpoint.clone());
			}

			state
				.entries
				.insert(observation.endpoint.clone(), EndpointStats::default());
		}

		if let Some(stats) = state.entries.get_mut(&observation.endpoint) {
			stats.observations = stats.observations.saturating_add(1);

			match observation.result {
				ResultKind::Delivered => {
					stats.delivered = stats.delivered.saturating_add(1);
				},

				ResultKind::Degraded => {
					stats.degraded = stats.degraded.saturating_add(1);
				},

				ResultKind::Failed => {
					stats.failed = stats.failed.saturating_add(1);
				},

				ResultKind::Gap => {
					stats.gaps = stats.gaps.saturating_add(1);
				},
			}

			if observation.fidelity.rank() > stats.best_fidelity.rank() {
				stats.best_fidelity = observation.fidelity;
			}
		}
	}

	/// Snapshot the cumulative counters and retained per-endpoint statistics.
	pub fn report(&self) -> ObservationReport {
		let state = self.lock();

		// BBTreeMap iterates in key order, so the report is sorted by endpoint.
		let endpoints: Vec<(String, EndpointStats)> = state
			.entries
			.iter()
			.map(|(name, stats)| (name.clone(), stats.clone()))
			.collect();

		ObservationReport {
			total: state.total,

			delivered: state.delivered,

			degraded: state.degraded,

			failed: state.failed,

			gaps: state.gaps,

			evicted: state.evicted,

			endpoints,
		}
	}
}

#[cfg(test)]
mod Tests {
	use super::*;
	use crate::Routing::{Fidelity, Route};

	#[test]
	fn Recover_Poisoned_Lock_And_Keep_Bounded_Ownership() {
		let Ledger = Ledger::new(2);

		let Poisoned =
			std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				let _Guard = Ledger.lock();

				panic!("poison the ledger");
			}));

		assert!(Poisoned.is_err());

		assert!(Ledger.inner.is_poisoned());

		Ledger.record(&Observation::new(
			"endpoint:poisoned",
			Route::Native,
			"native:poisoned",
			Fidelity::Exact,
			ResultKind::Delivered,
		));

		assert_eq!(Ledger.total(), 1);

		assert_eq!(Ledger.len(), 1);

		// Outcome additivity and highest-fidelity ownership per retained
		// endpoint.
		Ledger.record(&Observation::new(
			"endpoint:poisoned",
			Route::Delegate,
			"delegate:poisoned",
			Fidelity::Degraded,
			ResultKind::Gap,
		));

		let Report = Ledger.report();

		assert_eq!(Report.total, 2);

		assert_eq!(Report.delivered, 1);

		assert_eq!(Report.gaps, 1);

		assert_eq!(
			Report.delivered + Report.degraded + Report.failed + Report.gaps,
			Report.total
		);

		assert_eq!(Report.endpoints[0].0, "endpoint:poisoned");

		assert_eq!(Report.endpoints[0].1.best_fidelity, Fidelity::Exact);

		// Bounded ownership: capacity evicts the oldest endpoint, cumulative
		// counters keep counting evicted observations, and report stays sorted.
		let Bounded = Ledger::new(1);

		Bounded.record(&Observation::new(
			"b",
			Route::Native,
			"native",
			Fidelity::Exact,
			ResultKind::Delivered,
		));

		Bounded.record(&Observation::new(
			"a",
			Route::Native,
			"native",
			Fidelity::Exact,
			ResultKind::Failed,
		));

		let Bounded_Report = Bounded.report();

		assert!(Bounded.len() <= Bounded.capacity());

		assert_eq!(Bounded.evicted(), 1);

		assert_eq!(Bounded_Report.total, 2);

		assert_eq!(Bounded_Report.endpoints.len(), 1);

		assert_eq!(Bounded_Report.endpoints[0].0, "a");
	}
}
