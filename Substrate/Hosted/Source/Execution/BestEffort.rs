//! # Hosted::Execution::BestEffort: predictable best-effort outcomes, bounded retry and counters
//!
//! ## Contract
//!
//! - `Outcome<T>` MUST name every predictable degradation in one closed enum:
//!   `Delivered`, `Queued`, `Degraded`, `Skipped`, `Dropped` and `Failed`.
//! - `RetryPolicy` MUST bound attempts to `1..=MAX_ATTEMPTS`; a zero request is
//!   clamped to one and a larger-than-maximum request to `MAX_ATTEMPTS`, never
//!   unbounded.
//! - `RetryPolicy::best_effort` MUST mark a policy whose exhausted retries a
//!   consuming runtime settles as degraded; `is_best_effort` MUST return that
//!   flag and default to false. The flag is metadata for consumers such as
//!   Reactor's `AttemptPolicy` hook; `Attempt::run` still reports `Failed` on
//!   exhaustion because `Outcome::Degraded` carries a fallback value.
//! - `Attempt::run` / `Attempt::run_with` MUST stop after the policy's attempt
//!   bound, retry only errors classified as retryable, sleep the fixed backoff
//!   (or deterministic exponential delay when configured) between attempts, and
//!   return the outcome plus the attempt count; it MUST NOT panic.
//! - `Skip::guard` / `Skip::filter` MUST turn a false condition or predicate
//!   into `Skipped` with the reason and pass a true one through as `Delivered`.
//! - `Metrics` MUST count attempts and each outcome category with saturating
//!   integer increments.
//! - This module is the one owner and has no second implementation; callers
//!   import `Hosted::Execution::BestEffort` directly.
//!
//! ## Limits
//!
//! - In-process only; no persistence or jitter. Exponential backoff is
//!   deterministic and capped by `RetryPolicy`'s maximum delay.
//! - `RetryPolicy` sleeps either one fixed delay or `base * 2^(n - 1)` capped
//!   at `maximum` after failed attempt `n`.
//! - `Skip` is a pure decision; callers decide what a skipped item means for
//!   their domain.
//! - `Outcome` is a value vocabulary; it does not schedule or deliver anything
//!   by itself.

#[path = "BestEffort/Attempt.rs"]
mod Attempt_Impl;

pub use Attempt_Impl::Attempt;

#[path = "BestEffort/Attempted.rs"]
mod Attempted_Impl;

pub use Attempted_Impl::Attempted;

#[path = "BestEffort/Metrics.rs"]
mod Metrics_Impl;

pub use Metrics_Impl::Metrics;

#[path = "BestEffort/Outcome.rs"]
mod Outcome_Impl;

pub use Outcome_Impl::Outcome;

#[path = "BestEffort/OutcomeKind.rs"]
mod OutcomeKind_Impl;

pub use OutcomeKind_Impl::OutcomeKind;

#[path = "BestEffort/RetryPolicy.rs"]
mod RetryPolicy_Impl;

pub use RetryPolicy_Impl::RetryPolicy;

#[path = "BestEffort/Retryable.rs"]
mod Retryable_Impl;

pub use Retryable_Impl::Retryable;

#[path = "BestEffort/Skip.rs"]
mod Skip_Impl;

pub use Skip_Impl::Skip;
