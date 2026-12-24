//! # Tabular::Storage::Open::Lock::Retry: Retry

/// Retry a store operation that fails only because another process holds the
/// store lock, with bounded exponential backoff (12 attempts, ≈30 s total).
pub fn Fn<T>(Op:impl Fn() -> Result<T, String>) -> Result<T, String> {
	let mut Delay = 100u64;

	let mut Attempt = 0usize;

	loop {
		match Op() {
			Ok(Value) => return Ok(Value),

			Err(Cause) if Locked(&Cause) && Attempt < Lock_Attempts => {
				std::thread::sleep(std::time::Duration::from_millis(Delay));

				Delay = (Delay * 2).min(4000);

				Attempt += 1;
			},

			Err(Cause) => return Err(Cause),
		}
	}
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};
use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::Lock::Locked::Fn as Locked;
use crate::Storage::Open::Lock::Lock_Attempts::Const as Lock_Attempts;
