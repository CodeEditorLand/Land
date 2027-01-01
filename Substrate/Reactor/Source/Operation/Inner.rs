//! # Reactor::Operation::Inner: state shared by a runtime and its tasks
//!
//! ## Contract
//!
//! - `registry` MUST hold every live `Pending` behind one mutex so claiming a
//!   key, inserting a key and draining all keys are atomic.
//! - `permits` MUST bound in-flight operations; one owned permit is held by
//!   each spawned operation task until it exits.
//! - `mailbox` MUST be the bounded completion port feeding the proactor.
//! - `metrics` MUST hold the runtime's atomic counters.
//!
//! ## Limits
//!
//! - Shared through `Arc`; all state is in-process and bounded by
//!   `max_in_flight` plus the fixed counter set.

use std::sync::{Arc, Mutex};

use tokio::sync::Semaphore;

use super::{Completion, Metrics, Registry};
use crate::Port;

/// State shared by every `Operations` clone and every spawned operation task.
pub(super) struct Inner<T, E> {
	/// Live operations, keyed by the generational slab.
	pub(super) registry: Mutex<Registry<T, E>>,

	/// In-flight permits; one is held by each spawned operation task.
	pub(super) permits: Arc<Semaphore>,

	/// Bounded completion mailbox feeding the proactor.
	pub(super) mailbox: Port<Completion<T, E>>,

	/// Atomic counters.
	pub(super) metrics: Metrics,

	/// Configured in-flight bound.
	pub(super) max_in_flight: usize,
}
