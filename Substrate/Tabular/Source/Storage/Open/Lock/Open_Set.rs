//! # Tabular::Storage::Open::Lock::Open_Set: Open_Set

/// The stores this process currently has open for writing.
///
/// redb refuses a second open of the same store even inside the process that
/// already holds it, and reports the same error a cross-process lock refusal
/// produces. Tracking the open paths here lets `Write_Inner` tell the two
/// apart and fail fast instead of sleeping through the cross-process backoff
/// on a lock the process itself holds.
pub(in crate::Storage::Open) fn Fn() -> &'static Mutex<BBTreeSet<PathBuf>> {

	static Open:OnceLock<Mutex<BBTreeSet<PathBuf>>> = OnceLock::new();

	Open.get_or_init(|| Mutex::new(BBTreeSet::new()))
}

use std::{
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use bbtree::unsync::BBTreeSet;

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
