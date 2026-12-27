//! # Reactor::BestEffort::Attempt: bounded asynchronous retry helper
//!
//! ## Contract
//!
//! - `Attempt::run(policy, operation)` MUST call `operation(attempt)` with a
//!   1-based attempt number until it returns `Ok(value)` or the policy's
//!   attempt bound is spent, retrying only when `E: Retryable` says the error
//!   is retryable.
//! - `Attempt::run_with(policy, is_retryable, operation)` MUST do the same with
//!   an explicit classifier closure instead of the `Retryable` trait.
//! - On `Ok(value)` it MUST return `Attempted { outcome: Delivered(value),
//!   attempts, last_error: None }`.
//! - On an error it MUST stop immediately when the error is not retryable or
//!   when the attempt bound is reached, returning `Attempted { outcome: Failed
//!   { error: error.to_string(), attempts }, attempts, last_error: Some(error)
//!   }`.
//! - Between two attempts it MUST sleep the policy's `backoff_for_attempt`
//!   delay for the failed 1-based attempt once (fixed by default, exponential
//!   when configured); a zero delay MUST NOT sleep.
//! - The helper itself MUST NOT panic, unwrap or loop without a bound.
//!
//! ## Limits
//!
//! - The closure runs sequentially; attempts are never concurrent.
//! - A panic inside the caller's closure is not caught.
//! - The helper does not inspect the error beyond classification and its
//!   `Display` text; it does not deduplicate side effects.

/// The bounded asynchronous retry helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct Attempt;

impl Attempt {
	/// Run `operation` under `policy`, retrying only `Retryable` errors.
	pub async fn run<T, E, F, Fut>(
		policy:super::RetryPolicy,

		operation:F,
	) -> super::Attempted<T, E>
	where
		E: super::Retryable + std::fmt::Display,
		F: FnMut(u32) -> Fut,
		Fut: std::future::Future<Output = Result<T, E>>, {
		Self::run_with(policy, |error:&E| error.is_retryable(), operation).await
	}

	/// Run `operation` under `policy`, retrying only errors for which
	/// `is_retryable` returns true.
	pub async fn run_with<T, E, C, F, Fut>(
		policy:super::RetryPolicy,

		mut is_retryable:C,

		mut operation:F,
	) -> super::Attempted<T, E>
	where
		E: std::fmt::Display,
		C: FnMut(&E) -> bool,
		F: FnMut(u32) -> Fut,
		Fut: std::future::Future<Output = Result<T, E>>, {
		let max_attempts = policy.max_attempts();

		let mut attempt = 0u32;

		loop {
			attempt += 1;

			match operation(attempt).await {
				Ok(value) => {
					return super::Attempted {
						outcome:super::Outcome::delivered(value),

						attempts:attempt,

						last_error:None,
					};
				},

				Err(error) => {
					let can_retry =
						attempt < max_attempts && is_retryable(&error);

					if can_retry {
						let backoff = policy.backoff_for_attempt(attempt);

						if !backoff.is_zero() {
							tokio::time::sleep(backoff).await;
						}

						continue;
					}

					let detail = error.to_string();

					return super::Attempted {
						outcome:super::Outcome::failed(detail, attempt),

						attempts:attempt,

						last_error:Some(error),
					};
				},
			}
		}
	}
}
