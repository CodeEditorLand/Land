//! # Factory::Global::Clear: drop the cached lexicon
//!
//! ## Contract
//!
//! - `Fn()`: drops this thread's cached table so the next `Load::Fn` compiles
//!   it again.
//!
//! ## Limits
//!
//! - Affects the current thread only.

/// Drop this thread's cached table so the next `Fn` compiles it again.
pub fn Fn() { super::Cache::GLOBAL.with(|Cell| *Cell.borrow_mut() = None); }
