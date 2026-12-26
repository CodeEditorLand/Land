//! # Reactor::Operation::Run: drive one admitted operation to settlement
//!
//! ## Contract
//!
//! - `run` MUST hold the in-flight permit until it returns, so the permit is
//!   released only after the operation has settled and the task exits.
//! - Each attempt MUST race the attempt future against the cancellation signal
//!   and the operation deadline, in that priority order.
//! - A zero timeout MUST settle `TimedOut` before the first attempt is created,
//!   so an already-expired deadline never polls the future.
//! - A failed attempt MUST be retried only while attempts remain and the
//!   policy's `should_retry` accepts the error; the backoff sleep MUST itself
//!   be interruptible by cancellation and the deadline.
//! - The final outcome MUST be handed to `Settle::settle` so the single
//!   settlement path removes the slot, replies, counts and routes the
//!   completion.
//!
//! ## Limits
//!
//! - One task per admitted operation; no unbounded work is queued inside the
//!   task beyond the policy's bounded attempt loop.
//! - Cancellation is observed at await points only; a future that never yields
//!   cannot be preempted.
//! - A deadline that would overflow the monotonic clock is treated as no
//!   deadline (the operation is bounded only by cancellation and its policy).

use std::{
	future::Future,
	sync::{Arc, atomic::Ordering},
	time::Duration,
};

use tokio::{
	sync::{OwnedSemaphorePermit, watch},
	time::Instant,
};

use super::{
	AttemptPolicy,
	Cancelled_Impl::cancelled,
	Inner,
	Outcome,
	Settle_Impl::settle,
	Step_Impl::Step,
};

/// Drive one admitted operation to its single settlement.
pub(super) async fn run<T, E, F, Fut, P>(
	inner:Arc<Inner<T, E>>,

	key:crate::RequestKey,

	permit:OwnedSemaphorePermit,

	mut cancel:watch::Receiver<bool>,

	mut factory:F,

	policy:P,

	timeout:Option<Duration>,
) where
	T: Clone + Send + 'static,
	E: Clone + Send + 'static,
	F: FnMut(u32) -> Fut + Send + 'static,
	Fut: Future<Output = Result<T, E>> + Send + 'static,
	P: AttemptPolicy<E>, {
	// Released only when this task returns, after settlement has completed.
	let _permit = permit;

	// An already-expired deadline never polls the future: Tokio's timer wheel
	// may defer an immediate `sleep_until(now)`, so settle the zero case here.
	if timeout == Some(Duration::ZERO) {
		settle(&inner, key, Outcome::TimedOut).await;

		return;
	}

	// A huge timeout must never panic on clock overflow; an unrepresentable
	// deadline is effectively no deadline.
	let deadline =
		timeout.and_then(|duration| Instant::now().checked_add(duration));

	let max_attempts = policy.max_attempts().max(1);

	let mut attempt = 0u32;

	let outcome = loop {
		attempt += 1;

		let future = factory(attempt);

		tokio::pin!(future);

		let step = tokio::select! {
			biased;

			_ = cancelled(&mut cancel) => Step::Cancelled,

			_ = deadline_at(deadline) => Step::TimedOut,

			result = future.as_mut() => Step::Settled(result),
		};

		match step {
			Step::Settled(Ok(value)) => break Outcome::Completed(value),

			Step::Settled(Err(error)) => {
				let retry =
					attempt < max_attempts && policy.should_retry(&error);

				if !retry {
					break if policy.is_best_effort() {
						Outcome::Degraded(error)
					} else {
						Outcome::Failed(error)
					};
				}

				inner.metrics.retries.fetch_add(1, Ordering::Relaxed);

				let backoff = policy.backoff();

				if !backoff.is_zero() {
					let interrupted = tokio::select! {
						biased;

						_ = cancelled(&mut cancel) => Some(Outcome::Cancelled),

						_ = deadline_at(deadline) => Some(Outcome::TimedOut),

						_ = tokio::time::sleep(backoff) => None,
					};

					if let Some(outcome) = interrupted {
						break outcome;
					}
				}
			},

			Step::Cancelled => break Outcome::Cancelled,

			Step::TimedOut => break Outcome::TimedOut,
		}
	};

	settle(&inner, key, outcome).await;
}

/// Sleep until `deadline`, or forever when there is no deadline.
async fn deadline_at(deadline:Option<Instant>) {
	match deadline {
		Some(at) => tokio::time::sleep_until(at).await,

		None => std::future::pending::<()>().await,
	}
}
