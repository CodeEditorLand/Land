//! # Reactor::Routing::Ledger: bounded, thread-safe routing observations

use std::{collections::HashMap, sync::Mutex};

use super::{Observation, ObservationReport, ResultKind, SurfaceStats};

use crate::Ring;

/// Mutable state protected by the ledger mutex.
struct State {

	/// Retained surface names oldest first.
	order:Ring<String>,

	/// Per-surface counters for retained names.
	entries:HashMap<String, SurfaceStats>,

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

impl Ledger {

	/// Build a ledger retaining at most `capacity` distinct surfaces.
	pub fn new(capacity:usize) -> Self {
		Self {
			inner:Mutex::new(State {
				order:Ring::new(capacity),
				entries:HashMap::new(),
				total:0,
				delivered:0,
				degraded:0,
				failed:0,
				gaps:0,
				evicted:0,
			}),
		}
	}

	/// Lock state, recovering a poisoned guard.
	fn lock(&self) -> std::sync::MutexGuard<'_, State> {
		self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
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

		state.total += 1;

		match observation.result {
			ResultKind::Delivered => state.delivered += 1,

			ResultKind::Degraded => state.degraded += 1,

			ResultKind::Failed => state.failed += 1,

			ResultKind::Gap => state.gaps += 1,
		}

		if !state.entries.contains_key(&observation.surface) {
			if state.order.capacity() == 0 {
				state.evicted += 1;

				return;
			}

			if state.order.len() >= state.order.capacity() {
				if let Some(evicted) =
					state.order.push(observation.surface.clone())

				{
					state.entries.remove(&evicted);

					state.evicted += 1;
				}
			} else {
				state.order.push(observation.surface.clone());
			}

			state
				.entries
				.insert(observation.surface.clone(), SurfaceStats::default());
		}

		if let Some(stats) = state.entries.get_mut(&observation.surface) {
			stats.observations += 1;

			match observation.result {
				ResultKind::Delivered => stats.delivered += 1,

				ResultKind::Degraded => stats.degraded += 1,

				ResultKind::Failed => stats.failed += 1,

				ResultKind::Gap => stats.gaps += 1,
			}

			if observation.fidelity.rank() > stats.best_fidelity.rank() {
				stats.best_fidelity = observation.fidelity;
			}
		}
	}

	/// Snapshot the cumulative counters and retained per-surface statistics.
	pub fn report(&self) -> ObservationReport {
		let state = self.lock();

		let mut surfaces:Vec<(String, SurfaceStats)> = state
			.entries
			.iter()
			.map(|(name, stats)| (name.clone(), stats.clone()))
			.collect();

		surfaces.sort_by(|left, right| left.0.cmp(&right.0));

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
