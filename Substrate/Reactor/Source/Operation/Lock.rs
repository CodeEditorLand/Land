//! # Reactor::Operation::Lock: poison-tolerant registry locking
//!
//! ## Contract
//!
//! - `lock(mutex)` MUST return the guard, recovering the inner value when a
//!   previous holder panicked while the lock was held.
//!
//! ## Limits
//!
//! - A helper only; it never panics on poisoning and adds no fairness guarantee
//!   beyond the platform mutex.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Lock `mutex`, recovering the guard if a holder panicked.
pub(super) fn lock<T>(mutex:&Mutex<T>) -> MutexGuard<'_, T> {

	mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
