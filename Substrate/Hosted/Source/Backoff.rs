//! # Hosted::Backoff: pure exponential backoff arithmetic
//!
//! ## Contract
//!
//! - `Exponential::Fn(<Attempt>, <Base>, <Maximum>) -> Duration`: returns `Base
//!   * 2^min(Attempt, 30)` clamped to `Maximum`.
//! - `Millis::Fn(<Attempt>, <BaseMilliseconds>, <MaximumMilliseconds>) -> u64`:
//!   the same arithmetic in whole milliseconds.
//! - `MUST` be total: zero `Base` or zero `Maximum` yields zero, `Base` above
//!   `Maximum` yields `Maximum`, and a multiplication overflow or an `Attempt`
//!   past 30 saturates to `Maximum` instead of panicking or wrapping.
//!
//! ## Limits
//!
//! - `Policy` owns the named operation-class budgets, retry ledger and
//!   nested-call guard over this arithmetic; it is also pure and takes
//!   caller-supplied monotonic milliseconds.
//! - Pure delay arithmetic and policy ledger only: no clock, no sleep, no
//!   jitter and no future polling. Callers own timers, cancellation select and
//!   scheduling through `Reactor`/`Reactive`.
//! - The exponent is capped at 30 so the factor always fits `u32`; a caller
//!   whose `Maximum` exceeds `Base * 2^30` cannot ask for a larger step.

pub mod Exponential;

pub mod Millis;

pub mod Policy;
