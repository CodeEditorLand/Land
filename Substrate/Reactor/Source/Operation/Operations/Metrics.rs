//! # Reactor::Operation::Operations::Metrics: snapshot the runtime counters
//!
//! ## Contract
//!
//! - `metrics()` MUST return a `MetricsSnapshot` copied from the runtime's
//!   shared atomic counters.
//!
//! ## Limits
//!
//! - Reads each counter independently; not a transactional snapshot.

use super::{super::MetricsSnapshot, Operations};

impl<T, E> Operations<T, E> {

	/// Copy the runtime's counters into a snapshot.
	pub fn metrics(&self) -> MetricsSnapshot { self.inner.metrics.snapshot() }
}
