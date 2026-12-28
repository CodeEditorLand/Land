//! # Reactor::Routing::Ledger: bounded, thread-safe routing observations
//!
//! ## Contract
//!
//! - `record` MUST count every observation in the cumulative global counters,
//!   even when the surface is not retained.
//! - A new surface MUST be retained in arrival order when capacity allows; at
//!   capacity it MUST evict the oldest retained surface and count one eviction;
//!   at zero capacity it MUST retain nothing and count the observation as
//!   evicted.
//! - Per-surface statistics MUST count observations by result kind and keep the
//!   highest fidelity ever observed while retained.
//! - `report` MUST return cumulative counters plus retained per-surface
//!   statistics sorted by surface name.
//!
//! ## Limits
//!
//! - In-process and non-durable; all counters saturate at `u64::MAX` instead of
//!   overflowing, and a poisoned lock is recovered.

use std::sync::Mutex;

use bbtree::unsync::BBTreeMap;

use super::{Observation, ObservationReport, ResultKind, SurfaceStats};

use crate::Ring;

/// Mutable state protected by the ledger mutex.
struct State {

	/// Retained surface names oldest first.
	order:Ring<String>,

	/// Per-surface counters for retained names.
	entries:BBTreeMap<String, SurfaceStats>,

	/// Cumulative observations.
	total:u64,

	/// Cumulative normally delivered observations.
	delivered:u64,

	/// Cumulative degraded observations.
	degraded:u64,

	/// Cumulative failed observations.
	failed:u64,

	/// Cumulative gap observations.
	gaps:u64,

	/// Cumulative evictions from the retained window.
	evicted:u64,
}

/// A bounded observation ledger keyed by surface name.
pub struct Ledger {

	/// Guarded bounded state.
	inner:Mutex<State>,
}

impl std::fmt::Debug for Ledger {

	fn fmt(&self, formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter.debug_struct("Ledger").finish_non_exhaustive()
	}
}

impl Ledger {

	/// Build a ledger retaining at most `capacity` distinct surfaces.
	pub fn new(capacity:usize) -> Self {
		Self {
			inner:Mutex::new(State {
				order:Ring::new(capacity),
				entries:BBTreeMap::new(),
				total:0,
				delivered:0,
				degraded:0,
				failed:0,
				gaps:0,
				evicted:0,
			}),
		}
	}

	/// Lock state, recovering a poisoned guard through
	/// `Hosted::Poison::Recover::Fn`.
	fn lock(&self) -> std::sync::MutexGuard<'_, State> {
		self.inner.lock().unwrap_or_else(Hosted::Poison::Recover::Fn)
	}

	/// Fixed maximum number of retained surfaces.
	pub fn capacity(&self) -> usize { self.lock().order.capacity() }

	/// Number of retained surfaces.
	pub fn len(&self) -> usize { self.lock().entries.len() }

	/// Whether no surface is retained.
	pub fn is_empty(&self) -> bool { self.lock().entries.is_empty() }

	/// Cumulative observations recorded.
	pub fn total(&self) -> u64 { self.lock().total }

	/// Cumulative evictions.
	pub fn evicted(&self) -> u64 { self.lock().evicted }

	/// Record one observation.
	pub fn record(&self, observation:&Observation) {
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

		if !state.entries.contains_key(&observation.surface) {
			if state.order.capacity() == 0 {
				state.evicted = state.evicted.saturating_add(1);

				return;
			}

			if state.order.len() >= state.order.capacity() {
				if let Some(evicted) =
					state.order.push(observation.surface.clone())

				{
					state.entries.remove(&evicted);

					state.evicted = state.evicted.saturating_add(1);
				}
			} else {
				state.order.push(observation.surface.clone());
			}

			state
				.entries
				.insert(observation.surface.clone(), SurfaceStats::default());
		}

		if let Some(stats) = state.entries.get_mut(&observation.surface) {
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

	/// Snapshot the cumulative counters and retained per-surface statistics.
	pub fn report(&self) -> ObservationReport {
		let state = self.lock();

		// BBTreeMap iterates in key order, so the report is sorted by surface.
		let surfaces:Vec<(String, SurfaceStats)> = state
			.entries
			.iter()
			.map(|(name, stats)| (name.clone(), stats.clone()))
			.collect();

		ObservationReport {
			total:state.total,

			delivered:state.delivered,

			degraded:state.degraded,

			failed:state.failed,

			gaps:state.gaps,

			evicted:state.evicted,

			surfaces,
		}
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	use crate::Routing::{Fidelity, Route};

	#[test]
	fn Poisoned_Ledger_Lock_Is_Recovered() {
		let Ledger = Ledger::new(4);

		let Poisoned =
			std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				let _Guard = Ledger.lock();

				panic!("poison the ledger");
			}));

		assert!(Poisoned.is_err());

		assert!(Ledger.inner.is_poisoned());

		Ledger.record(&Observation::new(
			"surface:poisoned",

			Route::Native,

			"native:poisoned",

			Fidelity::Exact,

			ResultKind::Delivered,
		));

		assert_eq!(Ledger.total(), 1);

		assert_eq!(Ledger.len(), 1);

		let Report = Ledger.report();

		assert_eq!(Report.total, 1);

		assert_eq!(Report.delivered, 1);

		assert_eq!(Report.surfaces[0].0, "surface:poisoned");
	}
}
