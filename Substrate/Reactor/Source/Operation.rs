//! # Reactor::Operation: completion-driven operation runtime over Actor::Proactor
//!
//! ## Contract
//!
//! - `Operations::submit` / `submit_with` MUST admit an async operation only
//!   after acquiring one of at most `max_in_flight` permits, register a
//!   `Pending` entry in a `RequestSlab` under a fresh generational
//!   `RequestKey`, and spawn the operation on the current Tokio runtime.
//! - `try_submit` / `try_submit_with` MUST NOT wait: when every permit is taken
//!   they MUST return `SubmitError::Overloaded` with the unstarted operation
//!   returned to the caller. No future or task is queued inside the runtime
//!   beyond the in-flight bound.
//! - Every admitted operation MUST settle exactly once: either the task's
//!   future finishes (`Completed` / `Failed` / `Degraded`), its deadline
//!   elapses (`TimedOut`), cancellation or caller-handle drop is observed
//!   (`Cancelled`), or `complete(key, outcome)` delivers an external outcome.
//! - Settlement MUST remove the `Pending` entry, fire the cancellation signal,
//!   release the in-flight permit, reply once to the caller's
//!   `OperationHandle`, update the atomic counters and send one typed
//!   `Completion { key, outcome }` to the proactor's bounded mailbox.
//! - `cancel(key)` / `cancel_all()` MUST settle live operations as `Cancelled`;
//!   `cancel` on a stale key MUST return `false`.
//! - `complete(key, outcome)` MUST reject a stale key (already settled,
//!   cancelled or reused with a newer generation) with
//!   `CompletionStatus::Stale`: it MUST NOT reply, route a completion or alias
//!   the new occupant of the slab slot. Late results for stale keys increment
//!   `stale_completions`.
//! - Dropping an armed `OperationHandle` before it settles MUST signal
//!   cancellation so the pending slot and permit are reclaimed; `detach`
//!   disarms the handle and lets the operation finish for the proactor.
//! - `submit_with` / `try_submit_with` MUST retry a failed attempt up to the
//!   policy's attempt bound, sleeping `AttemptPolicy::backoff_for_attempt`
//!   after each failed attempt, and MUST stop early when the policy declines
//!   the error. A best-effort policy settles exhausted retries as `Degraded`,
//!   otherwise as `Failed`.
//! - Completion order MUST follow settlement order into the mailbox; the
//!   proactor receives them through the existing FIFO, batch-of-64
//!   `Actor::Proactor` runner and emits events to its sink in order.
//!
//! ## Limits
//!
//! - `T` and `E` must be `Clone` because the settled outcome is delivered both
//!   to the caller's reply and to the proactor's completion; wrap large
//!   payloads in `Arc` when cloning is costly.
//! - `submit` / `try_submit` / `submit_with` / `try_submit_with` require a
//!   Tokio runtime context (they spawn the operation task) and panic otherwise,
//!   exactly like `Actor::spawn_proactor`.
//! - Timeout is one total deadline for the whole operation, including retries
//!   and backoff; a zero timeout settles `TimedOut` without polling the future.
//!   A timeout so large that the deadline overflows the monotonic clock is
//!   treated as no deadline instead of panicking. Cancellation is cooperative
//!   at await points: a future that never yields cannot be preempted. If
//!   cancellation was already signalled before a zero timeout, the operation
//!   settles `Cancelled` because cancellation has priority over the deadline.
//! - A panicking attempt factory or future is contained at the attempt boundary
//!   and settles as `Cancelled` (there is no error value `E` for a `Failed`
//!   outcome), so its slot, permit and caller reply are still reclaimed. This
//!   relies on unwinding; in `panic = "abort"` builds a panicking attempt
//!   aborts the process. Each attempt future is boxed once so it can be polled
//!   through `catch_unwind` without unsafe code. A panic inside a caller-
//!   provided `AttemptPolicy` method is not contained.
//! - `max_in_flight` and the proactor mailbox capacity are clamped to
//!   `Semaphore::MAX_PERMITS` so absurd bounds cannot panic at construction.
//! - The cancellation signal is a `tokio::sync::watch` channel; no `tokio-util`
//!   dependency is required. The mailbox capacity is the proactor port's
//!   capacity; a full mailbox back-pressures settlement tasks (after the
//!   caller's reply has already been sent).
//! - `Metrics` counters are relaxed atomics; `MetricsSnapshot` reads each
//!   counter independently and is not a transactional snapshot across counters.
//! - Dropping a caller handle is counted and routed as `Cancelled`; there is no
//!   separate "abandoned" outcome.
//! - `RetryPolicy` retries every error. Error classification (for example
//!   `Hosted::Execution::BestEffort::Retryable`) plugs in by implementing
//!   `AttemptPolicy<E>` on a caller-owned policy type; the Hosted best-effort
//!   owner is not imported here. `RetryPolicy` offers a fixed delay or
//!   deterministic exponential backoff (`with_exponential_backoff`, bounded by
//!   `MAX_ATTEMPTS` and a maximum delay).
//!
//! ## BestEffort seam
//!
//! `Hosted::Execution::BestEffort` can plug into this runtime without editing
//! either module: implement `AttemptPolicy<E>` for an adapter (or directly for
//! a local policy) where `max_attempts` / `backoff` / `backoff_for_attempt`
//! delegate to `BestEffort::RetryPolicy`, `should_retry` delegates to
//! `BestEffort::Retryable::is_retryable`, and `is_best_effort` selects
//! `Degraded` on exhaustion. An adapter that only delegates `backoff` keeps
//! the fixed delay; forward `backoff_for_attempt` to preserve an exponential
//! schedule. Alternatively a factory passed to `submit_with`
//! may await `BestEffort::Attempt::run` itself and map its `Attempted` result
//! into `Result<T, E>`; the runtime then owns admission, cancellation,
//! timeout, metrics and completion routing.
//!
//! Because: a proactor needs one bounded place that owns operation
//! lifetimes, generational correlation, cancellation and completion
//! delivery so state machines only react to settled completions.

#[path = "Operation/AttemptPolicy.rs"]
mod AttemptPolicy_Impl;

pub use AttemptPolicy_Impl::AttemptPolicy;

#[path = "Operation/Cancelled.rs"]
mod Cancelled_Impl;

#[path = "Operation/Completion.rs"]
mod Completion_Impl;

pub use Completion_Impl::Completion;

#[path = "Operation/CompletionStatus.rs"]
mod CompletionStatus_Impl;

pub use CompletionStatus_Impl::CompletionStatus;

#[path = "Operation/Inner.rs"]
mod Inner_Impl;

use Inner_Impl::Inner;

#[path = "Operation/Lock.rs"]
mod Lock_Impl;

#[path = "Operation/Metrics.rs"]
mod Metrics_Impl;

pub use Metrics_Impl::Metrics;

#[path = "Operation/MetricsSnapshot.rs"]
mod MetricsSnapshot_Impl;

pub use MetricsSnapshot_Impl::MetricsSnapshot;

#[path = "Operation/OperationError.rs"]
mod OperationError_Impl;

pub use OperationError_Impl::OperationError;

#[path = "Operation/OperationHandle.rs"]
mod OperationHandle_Impl;

pub use OperationHandle_Impl::OperationHandle;

#[path = "Operation/Operations.rs"]
mod Operations_Impl;

pub use Operations_Impl::Operations;

#[path = "Operation/Outcome.rs"]
mod Outcome_Impl;

pub use Outcome_Impl::Outcome;

#[path = "Operation/Pending.rs"]
mod Pending_Impl;

use Pending_Impl::Pending;

#[path = "Operation/Registry.rs"]
mod Registry_Impl;

use Registry_Impl::Registry;

#[path = "Operation/RetryPolicy.rs"]
mod RetryPolicy_Impl;

pub use RetryPolicy_Impl::RetryPolicy;

#[path = "Operation/Run.rs"]
mod Run_Impl;

#[path = "Operation/Settle.rs"]
mod Settle_Impl;

#[path = "Operation/Spawn_Operations.rs"]
mod Spawn_Operations_Impl;

pub use Spawn_Operations_Impl::spawn_operations;

#[path = "Operation/Step.rs"]
mod Step_Impl;

#[path = "Operation/SubmitError.rs"]
mod SubmitError_Impl;

pub use SubmitError_Impl::SubmitError;
