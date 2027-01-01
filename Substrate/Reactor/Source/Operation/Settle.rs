//! # Reactor::Operation::Settle: the single settlement path of an operation
//!
//! ## Contract
//!
//! - `settle` MUST claim the key by removing its `Pending` entry under the
//!   registry lock; when the key is stale it MUST return
//!   `CompletionStatus::Stale`, increment `stale_completions` only when the
//!   outcome carries a result, and MUST NOT reply or route anything.
//! - `deliver` MUST fire the cancellation signal, advance exactly one outcome
//!   counter, send the reply once (ignoring a dropped receiver) and then send
//!   one `Completion { key, outcome }` into the bounded mailbox, waiting for
//!   capacity.
//! - `settle` on a live key MUST return `CompletionStatus::Delivered`.
//!
//! ## Limits
//!
//! - Exactly one caller can win a key because slab removal is the atomic claim;
//!   all other settlements for that key (including ones carrying a reused
//!   slot's older generation) are stale.
//! - The reply is delivered before the mailbox send, so caller latency is not
//!   coupled to proactor back-pressure.

use std::sync::{Arc, atomic::Ordering};

use super::{
	Completion,
	CompletionStatus,
	Inner,
	OperationError,
	Outcome,
	Pending,
};
use crate::RequestKey;

/// Claim a live operation and deliver its outcome, or reject a stale key.
pub(super) async fn settle<T, E>(
	inner: &Arc<Inner<T, E>>,

	key: RequestKey,

	outcome: Outcome<T, E>,
) -> CompletionStatus
where
	T: Clone + Send + 'static,
	E: Clone + Send + 'static, {
	let pending = {
		let mut registry = super::Lock_Impl::lock(&inner.registry);

		let pending = registry.remove(key);

		if pending.is_some() {
			inner.metrics.active.fetch_sub(1, Ordering::Relaxed);
		}

		pending
	};

	let Some(pending) = pending else {
		if outcome.is_result() {
			inner.metrics.stale_completions.fetch_add(1, Ordering::Relaxed);
		}

		return CompletionStatus::Stale;
	};

	deliver(inner, key, pending, outcome).await;

	CompletionStatus::Delivered
}

/// Deliver `outcome` for an already-claimed pending operation.
pub(super) async fn deliver<T, E>(
	inner: &Arc<Inner<T, E>>,

	key: RequestKey,

	pending: Pending<T, E>,

	outcome: Outcome<T, E>,
) where
	T: Clone + Send + 'static,
	E: Clone + Send + 'static, {
	// Wake a still-running task so it drops its future and releases its permit.
	// A deadline settlement carries the typed deadline reason; every other
	// settlement cancels the scope with the default request reason.
	match &outcome {
		Outcome::TimedOut => {
			let _ = pending
				.cancel
				.Cancel_With(Hosted::Time::Cancel_Reason::Deadline);
		},

		_ => {
			let _ = pending.cancel.Cancel();
		},
	}

	match &outcome {
		Outcome::Completed(_) => {
			inner.metrics.completed.fetch_add(1, Ordering::Relaxed);
		},

		Outcome::Failed(_) => {
			inner.metrics.failed.fetch_add(1, Ordering::Relaxed);
		},

		Outcome::Degraded(_) => {
			inner.metrics.degraded.fetch_add(1, Ordering::Relaxed);
		},

		Outcome::Cancelled => {
			inner.metrics.cancelled.fetch_add(1, Ordering::Relaxed);
		},

		Outcome::TimedOut => {
			inner.metrics.timed_out.fetch_add(1, Ordering::Relaxed);
		},
	}

	let _ = pending.reply.send(match &outcome {
		Outcome::Completed(value) => Ok(value.clone()),

		Outcome::Failed(error) => Err(OperationError::Failed(error.clone())),

		Outcome::Degraded(error) => {
			Err(OperationError::Degraded(error.clone()))
		},

		Outcome::Cancelled => Err(OperationError::Cancelled),

		Outcome::TimedOut => Err(OperationError::TimedOut),
	});

	let _ = inner.mailbox.send(Completion { key, outcome }).await;
}
