//! # Hosted::Execution::Recovery: one typed recovery policy per operation class
//!
//! ## Contract
//!
//! - `Action` MUST name every predictable recovery action in one closed enum:
//!   `Retry`, `Fallback`, `Degrade`, `Refuse`, `Report` and `Fatal`.
//! - `OperationClass` names every operation family that owns a recovery
//!   decision; `Policies` is the single authored table with exactly one
//!   `Policy_Row` per class.
//! - `Policy::Resolve(Class)` MUST return one `Policy` per class whose `Budget`
//!   is `Hosted::Backoff::Policy::Policy::Resolve(Row.Backoff_Class)`, so
//!   attempts, total budget, attempt timeout and backoff bounds stay owned by
//!   the shared backoff operation-class table and never drift.
//! - `Policy` MUST carry retryability, idempotency, jitter, a diagnostic code
//!   from `Hosted::ErrorTaxonomy::Entry::Table::Const` and an optional fallback
//!   route.
//! - `Decide(Policy, Failure_Class, Attempts_Used, Remaining, Seed)` MUST be
//!   pure and total: it returns `Action::Retry` with a bounded, jittered delay
//!   only when the policy action is `Retry`, the failure class is retryable,
//!   replay is safe for the policy's idempotency, attempts remain and the delay
//!   is strictly smaller than the remaining budget; otherwise it returns the
//!   policy's `Exhausted` action with no delay. Cancellation always refuses.
//! - `Outcome::{Label, Describe, Describe_Bounded, Describe_Clipped,
//!   Failure_Detail, Classify}` are the single owners of best-effort outcome
//!   labels, detail text and failure classification so callers never repeat
//!   `match Outcome` decisions.
//! - No clock, sleep, spawn or I/O here: callers own time through
//!   `Hosted::Time::Clock`/`Scope` and execution through `BestEffort::Attempt`
//!   or `Reactor::Operation`.
//!
//! ## Limits
//!
//! - Jitter is deterministic from `(Seed, Attempt)` rather than random; pass a
//!   stable per-operation seed when de-synchronising retries matters.
//! - `Decide` is a pure decision; it does not run the attempt, sleep the delay
//!   or mutate counters.
//! - Budgets are the shared backoff ceilings; a caller that needs a narrower
//!   bound passes a smaller `Remaining` or uses `Backoff::Policy::Narrow`
//!   before building its own policy, never a second numeric table.

#[path = "Recovery/Action.rs"]
mod Action_Impl;

pub use Action_Impl::Action;

#[path = "Recovery/Decision.rs"]
mod Decision_Impl;

pub use Decision_Impl::{Decide, Decision};

#[path = "Recovery/Failure_Class.rs"]
mod Failure_Class_Impl;

pub use Failure_Class_Impl::Failure_Class;

#[path = "Recovery/Idempotency.rs"]
mod Idempotency_Impl;

pub use Idempotency_Impl::Idempotency;

#[path = "Recovery/Jitter.rs"]
mod Jitter_Impl;

pub use Jitter_Impl::Jitter;

#[path = "Recovery/OperationClass.rs"]
mod OperationClass_Impl;

pub use OperationClass_Impl::OperationClass;

#[path = "Recovery/Outcome.rs"]
pub mod Outcome;

#[path = "Recovery/Policies.rs"]
mod Policies_Impl;

pub use Policies_Impl::Policies;

#[path = "Recovery/Policy.rs"]
mod Policy_Impl;

pub use Policy_Impl::Policy;

#[path = "Recovery/Policy_Row.rs"]
mod Policy_Row_Impl;

pub use Policy_Row_Impl::Policy_Row;

#[path = "Recovery/Retryability.rs"]
mod Retryability_Impl;

pub use Retryability_Impl::Retryability;
