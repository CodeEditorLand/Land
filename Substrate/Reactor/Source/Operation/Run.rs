//! # Reactor::Operation::Run: drive one admitted operation to settlement
//!
//! ## Contract
//!
//! - `run` MUST hold the in-flight permit until it returns, so the permit is
//!   released only after the operation has settled and the task exits.
//! - Each attempt MUST race the attempt future against the cancellation signal
//!   and the operation deadline, in that priority order.
//! - A zero timeout MUST settle `TimedOut` before the first attempt is created,
//!   so an already-expired deadline never polls the future; if cancellation was
//!   already signalled first it MUST settle `Cancelled` instead.
//! - A failed attempt MUST be retried only while attempts remain and the
//!   policy's `should_retry` accepts the error; the sleep uses
//!   `policy.backoff_for_attempt(attempt)` (fixed by default, exponential when
//!   configured) and MUST itself be interruptible by cancellation and the
//!   deadline.
//! - A panicking factory or attempt future MUST be contained at the attempt
//!   boundary and settle as `Cancelled` (the runtime has no error value `E` for
//!   a `Failed` outcome), so a panic cannot leak a slot, permit or reply.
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
//! - Panic containment requires unwinding; in `panic = "abort"` builds a
//!   panicking attempt aborts the process instead of settling.
//! - Only the attempt factory and future are contained; a panic inside a
//!   caller-provided `AttemptPolicy` method (`max_attempts`, `should_retry`,
//!   `backoff`, `backoff_for_attempt`, `is_best_effort`) still unwinds the
//!   operation task.
//! - Each attempt future is boxed once so it can be polled through
//!   `catch_unwind` without unsafe pin projection.

use std::{
	any::Any,
	future::Future,
	pin::Pin,
	sync::{Arc, atomic::Ordering},
	task::{Context, Poll},
	time::Duration,
};

use tokio::{sync::OwnedSemaphorePermit, time::Instant};
use Hosted::Time::Scope::Scope as Cancellation;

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
	inner: Arc<Inner<T, E>>,

	key: crate::RequestKey,

	permit: OwnedSemaphorePermit,

	cancel: Cancellation,

	mut factory: F,

	policy: P,

	timeout: Option<Duration>,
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
	// Cancellation still has priority when it was already signalled.
	if timeout == Some(Duration::ZERO) {
		let outcome = if cancel.Is_Cancelled() {
			Outcome::Cancelled
		} else {
			Outcome::TimedOut
		};

		settle(&inner, key, outcome).await;

		return;
	}

	// A huge timeout must never panic on clock overflow; an unrepresentable
	// deadline is effectively no deadline.
	let deadline = timeout.and_then(|duration| {
		Instant::from_std(Hosted::Time::System_Clock::System_Clock::Instant_Now())
			.checked_add(duration)
	});

	let max_attempts = policy.max_attempts().max(1);

	let mut attempt = 0u32;

	let outcome = loop {
		attempt += 1;

		// Contain a panicking factory as a control outcome so the pending slot
		// is still removed and the caller still receives a reply.
		let future =
			match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
				factory(attempt)
			})) {
				Ok(future) => future,

				Err(_) => break Outcome::Cancelled,
			};

		// Boxed once per attempt so `poll_catching` can project the pinned
		// future without unsafe code.
		let mut future = Box::pin(future);

		match tokio::select! {
			biased;

			_ = cancelled(&cancel) => Step::Cancelled,

			_ = deadline_at(deadline) => Step::TimedOut,

			result = poll_catching(future.as_mut()) => match result {
				Ok(result) => Step::Settled(result),

				Err(_) => Step::Panicked,
			},
		} {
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

				let backoff = policy.backoff_for_attempt(attempt);

				if !backoff.is_zero() {
					if let Some(outcome) = tokio::select! {
						biased;

						_ = cancelled(&cancel) => Some(Outcome::Cancelled),

						_ = deadline_at(deadline) => Some(Outcome::TimedOut),

						_ = tokio::time::sleep(backoff) => None,
					} {
						break outcome;
					}
				}
			},

			Step::Cancelled => break Outcome::Cancelled,

			Step::TimedOut => break Outcome::TimedOut,

			Step::Panicked => break Outcome::Cancelled,
		}
	};

	settle(&inner, key, outcome).await;
}

/// Poll `future` on wake-ups, converting a panic into `Err(payload)`.
async fn poll_catching<Fut>(
	mut future: Pin<&mut Fut>,
) -> Result<Fut::Output, Box<dyn Any + Send>>
where
	Fut: Future, {
	std::future::poll_fn(|cx: &mut Context<'_>| {
		match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			future.as_mut().poll(cx)
		})) {
			Ok(Poll::Ready(output)) => Poll::Ready(Ok(output)),

			Ok(Poll::Pending) => Poll::Pending,

			Err(payload) => Poll::Ready(Err(payload)),
		}
	})
	.await
}

/// Sleep until `deadline`, or forever when there is no deadline.
async fn deadline_at(deadline: Option<Instant>) {
	match deadline {
		Some(at) => tokio::time::sleep_until(at).await,

		None => std::future::pending::<()>().await,
	}
}
