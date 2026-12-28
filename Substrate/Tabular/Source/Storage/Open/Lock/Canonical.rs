//! # Tabular::Storage::Open::Lock::Canonical: Canonical

/// One canonical key per store path: the parent directory is resolved so a
/// relative path (`../../Target/Knowledge.redb`) and an absolute one name the
/// same store.
pub(in crate::Storage::Open) fn Fn(Store:&Path) -> PathBuf {

	match (
		Store.parent().and_then(|Each| std::fs::canonicalize(Each).ok()),

		Store.file_name(),
	) {
		(Some(Dir), Some(Name)) => Dir.join(Name),

		_ => Store.to_path_buf(),
	}
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
