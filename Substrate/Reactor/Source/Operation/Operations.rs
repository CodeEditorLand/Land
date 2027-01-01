//! # Reactor::Operation::Operations: the cloneable operation runtime handle
//!
//! ## Contract
//!
//! - Cloning MUST share the same slab registry, permit pool, completion mailbox
//!   and counters.
//! - `submit` / `try_submit` MUST admit one plain future; `submit_timeout` /
//!   `try_submit_timeout` MUST additionally bound the whole operation by one
//!   deadline; `submit_with` / `try_submit_with` MUST admit a retryable factory
//!   under an `AttemptPolicy` and an optional deadline.
//! - `cancel` / `cancel_all` MUST settle live operations as `Cancelled`;
//!   `complete` MUST deliver an externally produced outcome by key and reject
//!   stale keys.
//! - `metrics` MUST return a `MetricsSnapshot`; `in_flight`, `max_in_flight`
//!   and `is_closed` MUST report the runtime's current state.
//!
//! ## Limits
//!
//! - All admission methods that spawn require a Tokio runtime context.
//! - `T` and `E` must be `Clone` so the outcome can reach both the caller and
//!   the proactor; wrap large payloads in `Arc`.
//! - The runtime owns no unbounded queue: admission is bounded by the in-flight
//!   permit pool and completions are bounded by the proactor mailbox capacity.

#[path = "Operations/Admit.rs"]
mod Admit_Impl;

#[path = "Operations/Cancel.rs"]
pub mod Cancel;

#[path = "Operations/Cancel_All.rs"]
pub mod Cancel_All;

#[path = "Operations/Complete.rs"]
pub mod Complete;

#[path = "Operations/In_Flight.rs"]
pub mod In_Flight;

#[path = "Operations/Is_Closed.rs"]
pub mod Is_Closed;

#[path = "Operations/Max_In_Flight.rs"]
pub mod Max_In_Flight;

#[path = "Operations/Metrics.rs"]
pub mod Metrics;

#[path = "Operations/New.rs"]
pub mod New;

#[path = "Operations/Submit.rs"]
pub mod Submit;

#[path = "Operations/Submit_Timeout.rs"]
pub mod Submit_Timeout;

#[path = "Operations/Submit_With.rs"]
pub mod Submit_With;

#[path = "Operations/Try_Submit.rs"]
pub mod Try_Submit;

#[path = "Operations/Try_Submit_Timeout.rs"]
pub mod Try_Submit_Timeout;

#[path = "Operations/Try_Submit_With.rs"]
pub mod Try_Submit_With;

use std::sync::Arc;

use super::Inner;

/// A cloneable handle to one operation runtime.
pub struct Operations<T, E> {
	/// Shared runtime state.
	pub(super) inner: Arc<Inner<T, E>>,
}

impl<T, E> Clone for Operations<T, E> {
	fn clone(&self) -> Self { Self { inner: self.inner.clone() } }
}

impl<T, E> std::fmt::Debug for Operations<T, E> {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		formatter
			.debug_struct("Operations")
			.field("max_in_flight", &self.inner.max_in_flight)
			.field("in_flight", &self.in_flight())
			.field("is_closed", &self.is_closed())
			.finish()
	}
}
