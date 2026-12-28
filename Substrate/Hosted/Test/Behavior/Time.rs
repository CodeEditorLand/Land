//! # Hosted::Test::Behavior::Time: wall-clock epoch helpers
//!
//! ## Contract
//!
//! - `Epoch_Conversions_Saturate_Before_The_Epoch`: `Unix_Millis` and
//!   `Unix_Nanos` convert a timestamp and return `0` for a pre-epoch value; the
//!   `Now_*` readings are positive.
//! - `Clock_And_Format`: `Manual_Clock` advances wall and monotonic uptime
//!   together, `Set_Wall_Millis` moves wall only, deadlines use uptime,
//!   `System_Clock` reads the real clock, `Format` renders canonical UTC and
//!   fixed-offset timestamps, and `Sleep` resolves `Elapsed` or `Cancelled`.
//! - `Scope_Tree`: one typed cancellation/disposal scope tree propagates
//!   cancellation and typed reasons to descendants, expires monotonic deadlines
//!   on the injected clock, runs cleanup guards once in LIFO order, closes
//!   reply channels on cancellation and reports its state.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Time/Epoch_Conversions_Saturate_Before_The_Epoch.rs"]
pub mod Epoch_Conversions_Saturate_Before_The_Epoch;

#[path = "Time/Clock_And_Format.rs"]
pub mod Clock_And_Format;

#[path = "Time/Scope_Tree.rs"]
pub mod Scope_Tree;
