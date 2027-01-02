//! # Hosted::Platform::Process::Supervisor::Runtime::State::Lock: lock a standard mutex, recovering a poisoned guard

/// Locks a standard mutex, recovering a poisoned guard.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Fn<Value>(
	Mutex: &Mutex<Value>,
) -> MutexGuard<'_, Value> {
	Mutex.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

use std::sync::{Mutex, MutexGuard};
