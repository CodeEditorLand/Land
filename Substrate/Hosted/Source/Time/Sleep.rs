//! # Hosted::Time::Sleep: cancellable Tokio sleep helper
//!
//! ## Contract
//!
//! - `Outcome::{Elapsed, Cancelled}` names why a sleep finished.
//! - `Fn(Delay, &Cancellation) -> Outcome`: awaits `Delay` on the Tokio timer;
//!   if `Cancellation` is already cancelled it returns `Cancelled` without
//!   sleeping, and if cancellation arrives first it returns `Cancelled`
//!   immediately and drops the timer.
//! - A zero `Delay` returns `Elapsed` unless cancellation is already observed.
//!
//! ## Limits
//!
//! - Requires a Tokio runtime context; there is no ambient timer thread.
//! - Cancellation is checked before the timer (biased select), so a cancelled
//!   token always wins over a simultaneous deadline.
//! - This is the single sleep helper for owners that need a cancellable wait;
//!   `Hosted::Debounce::Timer::Timer` remains the generation-checked debounce timer.

/// Why a cancellable sleep finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
	/// The full delay elapsed.
	Elapsed,

	/// Cancellation was requested before the delay elapsed.
	Cancelled,
}

/// Sleeps `Delay` unless `Cancellation` is cancelled first.
pub async fn Fn(Delay: Duration, Cancellation: &Cancellation) -> Outcome {
	if Cancellation.Is_Cancelled() {
		return Outcome::Cancelled;
	}

	tokio::select! {
		biased;

		() = Cancellation.Cancelled() => Outcome::Cancelled,

		() = tokio::time::sleep(Delay) => Outcome::Elapsed,
	}
}

use std::time::Duration;

use super::Scope::Scope as Cancellation;
