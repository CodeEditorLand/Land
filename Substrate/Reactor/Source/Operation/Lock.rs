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

use std::sync::{Mutex, MutexGuard};

/// Lock `mutex`, recovering the guard through `Hosted::Poison::Recover::Fn`
/// if a holder panicked.
pub(super) fn lock<T>(mutex:&Mutex<T>) -> MutexGuard<'_, T> {

	mutex.lock().unwrap_or_else(Hosted::Poison::Recover::Fn)
}

#[cfg(test)]
mod Tests {
	use std::sync::{Arc, Mutex};

	use super::lock;

	#[test]
	fn Recover_Poisoned_Mutex_And_Preserve_Owned_Value() {
		let Value = Arc::new(Mutex::new(7u32));

		let Clone = Value.clone();

		let Worker = std::thread::spawn(move || {
			let _Guard = Clone.lock().unwrap();

			panic!("poison the mutex");
		});

		assert!(Worker.join().is_err());

		assert!(Value.is_poisoned());

		assert_eq!(*lock(Value.as_ref()), 7);

		// Recovered ownership: a write through the recovered guard is kept and
		// later acquisitions observe the same single owner.
		*lock(Value.as_ref()) = 11;

		assert_eq!(*lock(Value.as_ref()), 11);
	}
}

