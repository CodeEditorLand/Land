//! # Tabular::Storage::Open::Lock::Lock_Attempts: Lock_Attempts

/// How many times opening the writer waits for another process's lock.
///
/// A running `Maintain Build`, `Rest Server` or `Rest Facts` holds the
/// single-writer lock for the length of its store write; a nested step that
/// needs the same store retries with bounded exponential backoff instead of
/// aborting on the first refusal.
pub(in crate::Storage::Open) const Const:usize = 12;

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
