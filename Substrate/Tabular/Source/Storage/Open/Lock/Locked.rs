//! # Tabular::Storage::Open::Lock::Locked: Locked

/// Whether an open error is the redb single-writer lock refusal.
pub fn Fn(Cause:&str) -> bool {

	Cause.contains("Database already open")

		|| Cause.contains("Cannot acquire lock")

		|| Cause.to_lowercase().contains("lock")
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
