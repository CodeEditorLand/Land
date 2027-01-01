//! # Reactor::Operation::Operations::New: build an operation runtime
//!
//! ## Contract
//!
//! - `new(proactor, max_in_flight)` MUST build a runtime whose completions are
//!   sent through `proactor`'s bounded port and whose in-flight bound is
//!   `max_in_flight` clamped to `1..=Semaphore::MAX_PERMITS`.
//! - The runtime MUST start with an empty registry and zeroed counters.
//!
//! ## Limits
//!
//! - The mailbox capacity is the proactor port's capacity, fixed when the
//!   proactor was spawned.
//! - An in-flight bound above Tokio's `Semaphore::MAX_PERMITS` is clamped to
//!   that maximum instead of panicking at construction.
//! - `new` does not spawn anything and needs no runtime context; admission
//!   does.

use std::sync::{Arc, Mutex};

use tokio::sync::Semaphore;

use super::{
	super::{Completion, Inner, Metrics, Registry},
	Operations,
};
use crate::Actor::ProactorHandle;

impl<T, E> Operations<T, E>
where
	T: Clone + Send + 'static,
	E: Clone + Send + 'static,
{
	/// Build a runtime that routes completions to `proactor` and admits at
	/// most `max_in_flight` operations at a time (clamped to
	/// `1..=Semaphore::MAX_PERMITS`).
	pub fn new(
		proactor: ProactorHandle<Completion<T, E>>,

		max_in_flight: usize,
	) -> Self {
		let max_in_flight = max_in_flight.clamp(1, Semaphore::MAX_PERMITS);

		Self {
			inner: Arc::new(Inner {
				registry: Mutex::new(Registry::new()),

				permits: Arc::new(Semaphore::new(max_in_flight)),

				mailbox: proactor.port().clone(),

				metrics: Metrics::new(),

				max_in_flight,
			}),
		}
	}
}
