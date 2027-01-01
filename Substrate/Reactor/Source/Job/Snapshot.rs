//! # Reactor::Job::Snapshot: immutable point-in-time view of one broker
//!
//! ## Contract
//!
//! - Every state transition MUST publish a fresh `Arc<Snapshot<K, E>>` through
//!   `Latest`; `Handle::snapshot()` MUST return the newest published value
//!   without awaiting.
//! - `generation` MUST be the current session generation; `in_flight` MUST be
//!   the number of live flights; `closed` MUST be true once shutdown was
//!   processed; `max_in_flight` MUST be the normalized permit bound.
//! - `ledger` MUST hold retained rows oldest-first; `ledger_dropped` MUST be
//!   the cumulative ring eviction count; `runtime` MUST be
//!   `Operations::metrics()` while the runtime is alive and `None` after
//!   shutdown.
//!
//! ## Limits
//!
//! - A snapshot is a cloned value, not a live view; `Latest` coalesces
//!   intermediate snapshots for slow subscribers. `runtime` counters are read
//!   independently and are not a transactional snapshot across counters.

use super::{Counters_Impl::Counters, Record_Impl::Record};
use crate::MetricsSnapshot;

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot<K, E = ()> {
	/// Current session generation.
	pub generation: u64,

	/// Number of live flights.
	pub in_flight: usize,

	/// Whether the broker processed shutdown.
	pub closed: bool,

	/// Normalized permit bound.
	pub max_in_flight: usize,

	/// Cumulative lifecycle counters.
	pub counters: Counters,

	/// Retained ledger rows, oldest first.
	pub ledger: Vec<Record<K, E>>,

	/// Cumulative ledger evictions.
	pub ledger_dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub runtime: Option<MetricsSnapshot>,
}
