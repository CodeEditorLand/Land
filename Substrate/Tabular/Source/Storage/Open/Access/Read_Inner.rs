//! # Tabular::Storage::Open::Access::Read_Inner: Read_Inner

pub(in crate::Storage::Open) fn Fn(
	Store:&Path,
) -> Result<ReadOnlyDatabase, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	let mut Builder_ = Builder::new();

	Builder_.set_concurrency_mode(ConcurrencyMode::SingleWriter);

	S!(Context(Builder_.open_read_only(Store), Store.display()))
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
