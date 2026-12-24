//! # Tabular::Storage::Open::Access::Write_Inner: Write_Inner

pub(in crate::Storage::Open) fn Fn(Store:&Path) -> Result<Write_Db, String> {
	let Key = Canonical(Store);

	if Open_Set().lock().map(|Set| Set.contains(&Key)).unwrap_or(false) {
		return Err(format!(
			"{}: store already open in this process; reuse the held writer \
			 handle instead of reopening",
			Store.display()
		));
	}

	let mut Delay = 250u64;

	let mut Attempt = 0usize;

	loop {
		let mut Builder_ = Builder::new();

		Builder_.set_concurrency_mode(ConcurrencyMode::SingleWriter);

		match if Store.is_file() {
			S!(Context(Builder_.open(Store), Store.display()))
		} else {
			S!(Context(Builder_.create(Store), Store.display()))
		} {
			Ok(Inner) => {
				if let Ok(mut Set) = Open_Set().lock() {
					Set.insert(Key.clone());
				}

				return Ok(Write_Db { Inner, Key });
			},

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

use crate::Storage::Open::Access::Write_Db::Struct as Write_Db;
use crate::Storage::Open::Lock::Open_Set::Fn as Open_Set;
use crate::Storage::Open::Lock::Canonical::Fn as Canonical;
use crate::Storage::Open::Lock::Locked::Fn as Locked;
use crate::Storage::Open::Lock::Lock_Attempts::Const as Lock_Attempts;
