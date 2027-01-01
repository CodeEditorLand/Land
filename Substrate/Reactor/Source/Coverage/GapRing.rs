//! # Reactor::Coverage::GapRing: bounded, thread-safe registry of recent gaps
//!
//! ## Contract
//!
//! - `GapRing::new(capacity)` MUST retain at most `capacity` distinct gap
//!   methods, ordered oldest-first in a `Reactor::Ring`.
//! - `record(method, route, reason)` MUST increment `total` on every call. For
//!   a retained method it MUST increment that method's count and update its
//!   route and reason. For a new method at capacity it MUST evict the oldest
//!   method and increment `evicted`; at zero capacity it MUST retain nothing
//!   and count every record as evicted.
//! - `len()` MUST never exceed `capacity()`; `counts` MUST never hold more
//!   entries than `capacity()`; memory MUST NOT grow with unique methods.
//! - `entries()` MUST yield retained entries oldest-first with their counts.
//! - `total()` and `evicted()` MUST be cumulative and MUST NOT be reset by
//!   `clear()`; `clear()` MUST drop retained entries only.
//! - All methods MUST be safe to call from multiple threads; a poisoned lock
//!   MUST be recovered instead of panicking.
//! - All cumulative counters and per-method repeat counts MUST saturate at
//!   `u64::MAX` instead of overflowing.
//!
//! ## Limits
//!
//! - Counts apply only while a method stays in the retained window; evicted
//!   methods lose their per-method count (the scalar `total` and `evicted`
//!   remain cumulative).
//! - The ring stores method names and static metadata only, never arguments or
//!   payloads.

use std::sync::Mutex;

use bbtree::unsync::BBTreeMap;

use super::{Decision, GapEntry};
use crate::Ring;

/// Per-method route, reason and repeat count.
#[derive(Clone, Debug)]
struct GapCounts {
	/// The latest route recorded for the method.
	route: Decision,

	/// The latest static reason recorded for the method.
	reason: &'static str,

	/// Times the method was recorded while retained.
	count: u64,
}

/// Mutable state protected by the ring's mutex.
#[derive(Debug)]
struct GapState {
	/// Retained method names, oldest first; bounded by capacity.
	order: Ring<String>,

	/// Counts keyed by retained method name; never larger than capacity.
	counts: BBTreeMap<String, GapCounts>,

	/// Cumulative number of `record` calls.
	total: u64,

	/// Cumulative number of retained entries evicted (or refused at capacity
	/// 0).
	evicted: u64,
}

/// A bounded, thread-safe registry of recent gap methods with counts and
/// routes.
#[derive(Debug)]
pub struct GapRing {
	/// Guarded bounded state.
	inner: Mutex<GapState>,
}

impl GapRing {
	/// Build an empty gap ring bounded to `capacity` distinct methods.
	pub fn new(capacity: usize) -> Self {
		Self {
			inner: Mutex::new(GapState {
				order: Ring::new(capacity),

				counts: BBTreeMap::new(),

				total: 0,

				evicted: 0,
			}),
		}
	}

	/// Lock the state, recovering the guard through
	/// `Hosted::Poison::Recover::Fn` if a previous holder panicked.
	fn lock(&self) -> std::sync::MutexGuard<'_, GapState> {
		self.inner.lock().unwrap_or_else(Hosted::Poison::Recover::Fn)
	}

	/// The fixed maximum number of retained distinct methods.
	pub fn capacity(&self) -> usize { self.lock().order.capacity() }

	/// The number of retained distinct methods.
	pub fn len(&self) -> usize { self.lock().order.len() }

	/// Whether no method is retained.
	pub fn is_empty(&self) -> bool { self.lock().order.is_empty() }

	/// Cumulative number of `record` calls.
	pub fn total(&self) -> u64 { self.lock().total }

	/// Cumulative number of retained entries evicted or refused.
	pub fn evicted(&self) -> u64 { self.lock().evicted }

	/// Alias of `evicted`.
	pub fn dropped(&self) -> u64 { self.lock().evicted }

	/// Record one gap for `method`; returns the method's count while retained,
	/// or `0` when the ring has zero capacity.
	pub fn record(
		&self,

		method: &str,

		route: Decision,

		reason: &'static str,
	) -> u64 {
		let mut state = self.lock();

		state.total = state.total.saturating_add(1);

		if let Some(entry) = state.counts.get_mut(method) {
			entry.count = entry.count.saturating_add(1);

			entry.route = route;

			entry.reason = reason;

			return entry.count;
		}

		if state.order.capacity() == 0 {
			state.evicted = state.evicted.saturating_add(1);

			return 0;
		}

		if state.order.len() >= state.order.capacity() {
			if let Some(evicted_method) = state.order.push(method.to_string()) {
				state.counts.remove(&evicted_method);

				state.evicted = state.evicted.saturating_add(1);
			}
		} else {
			state.order.push(method.to_string());
		}

		state
			.counts
			.insert(method.to_string(), GapCounts { route, reason, count: 1 });

		1
	}

	/// The retained repeat count for `method`, or `0` when not retained.
	pub fn count(&self, method: &str) -> u64 {
		self.lock().counts.get(method).map(|entry| entry.count).unwrap_or(0)
	}

	/// The latest retained route for `method`, or `None` when not retained.
	pub fn route(&self, method: &str) -> Option<Decision> {
		self.lock().counts.get(method).map(|entry| entry.route)
	}

	/// The latest retained reason for `method`, or `None` when not retained.
	pub fn reason(&self, method: &str) -> Option<&'static str> {
		self.lock().counts.get(method).map(|entry| entry.reason)
	}

	/// Snapshot the retained entries oldest-first.
	pub fn entries(&self) -> Vec<GapEntry> {
		let state = self.lock();

		state
			.order
			.iter()
			.filter_map(|method| {
				state.counts.get(method).map(|entry| {
					GapEntry::new(
						method,
						entry.route,
						entry.reason,
						entry.count,
					)
				})
			})
			.collect()
	}

	/// Drop every retained entry; `total` and `evicted` stay cumulative.
	pub fn clear(&self) {
		let mut state = self.lock();

		state.order.clear();

		state.counts.clear();
	}
}

impl Clone for GapRing {
	fn clone(&self) -> Self {
		let state = self.lock();

		Self {
			inner: Mutex::new(GapState {
				order: state.order.clone(),

				counts: state.counts.clone(),

				total: state.total,

				evicted: state.evicted,
			}),
		}
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Recover_Poisoned_Lock_And_Keep_Bounded_Ownership() {
		let Ring = GapRing::new(2);

		let Poisoned =
			std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				let _Guard = Ring.lock();

				panic!("poison the gap ring");
			}));

		assert!(Poisoned.is_err());

		assert!(Ring.inner.is_poisoned());

		assert_eq!(
			Ring.record("poisoned:method", Decision::Delegate, "Recovered"),
			1
		);

		assert_eq!(
			Ring.record("poisoned:method", Decision::Native, "Updated"),
			2
		);

		assert_eq!(Ring.total(), 2);

		assert_eq!(Ring.len(), 1);

		assert_eq!(Ring.count("poisoned:method"), 2);

		assert_eq!(Ring.route("poisoned:method"), Some(Decision::Native));

		assert_eq!(Ring.reason("poisoned:method"), Some("Updated"));

		assert_eq!(Ring.entries().len(), 1);

		// Bounded ownership: the oldest retained method is evicted first, the
		// window never exceeds capacity, and cumulative counters survive clear.
		assert_eq!(Ring.record("second", Decision::Delegate, "Two"), 1);

		assert_eq!(Ring.record("third", Decision::Delegate, "Three"), 1);

		assert!(Ring.len() <= Ring.capacity());

		assert_eq!(Ring.len(), 2);

		assert_eq!(Ring.evicted(), 1);

		assert_eq!(Ring.count("poisoned:method"), 0);

		assert!(Ring.route("poisoned:method").is_none());

		let Total = Ring.total();

		Ring.clear();

		assert!(Ring.is_empty());

		assert_eq!(Ring.total(), Total);

		assert_eq!(Ring.evicted(), 1);

		let Empty = GapRing::new(0);

		assert_eq!(Empty.record("refused", Decision::Delegate, "Zero"), 0);

		assert_eq!(Empty.len(), 0);

		assert_eq!(Empty.evicted(), 1);
	}
}
