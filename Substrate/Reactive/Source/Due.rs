//! # Reactive::Schedule::Due: whether a schedule time is due
//!
//! ## Contract
//!
//! - `Is_Due::Fn` compares an instant as `<= Now`.
//! - `After::Fn` advances an ISO-8601 UTC instant by seconds.
//!
//! ## Limits
//!
//! - Pure comparison and arithmetic; no clock.

#[path = "Due/After.rs"]
pub mod After;

#[path = "Due/Is_Due.rs"]
pub mod Is_Due;
