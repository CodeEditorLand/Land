//! # Tabular::Storage::Open::Access::Repair: open with an integrity check and repair the store file
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<bool, String>` MUST open the store in
//!   `SingleWriter` mode with `set_check_integrity_on_open(true)` (create when
//!   absent), run `Database::check_integrity`, and return `true` when the file
//!   passed and `false` when it failed but was repaired; a file that cannot be
//!   repaired MUST be refused with the redb error.
//! - The store MUST join the in-process open set for the duration and leave it
//!   when the handle drops; a store already open for writing in this process
//!   MUST be refused like `Write::Fn`.
//!
//! ## Limits
//!
//! - Physical verification and repair only; derived metadata reconciliation
//!   stays with `LibraryStore::Derived::Repair`.

pub fn Fn(Store:&Path) -> Result<bool, String> {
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

		Builder_.set_check_integrity_on_open(true);

		let Opened = if Store.is_file() {
			Builder_.open(Store)
		} else {
			Builder_.create(Store)
		};

		match Opened {
			Ok(Inner) => {
				if let Ok(mut Set) = Open_Set().lock() {
					Set.insert(Key.clone());
				}

				let mut Handle = Write_Db::Struct { Inner, Key:Key.clone() };

				let Outcome = Handle.check_integrity();

				drop(Handle);

				return Outcome.map_err(|Problem| {
					format!("repair {}: {Problem}", Store.display())
				});
			},

			Err(Cause) => {
				let Cause = format!("{}: {Cause}", Store.display());

				if Locked(&Cause) && Attempt < Lock_Attempts {
					std::thread::sleep(std::time::Duration::from_millis(
						Delay,
					));

					Delay = (Delay * 2).min(4000);

					Attempt += 1;
				} else {
					return Err(Cause);
				}
			},
		}
	}
}

use std::path::Path;

use redb::{Builder, ConcurrencyMode};

use crate::Storage::Open::{
	Access::Write_Db::Struct as Write_Db,
	Lock::{
		Canonical::Fn as Canonical,
		Lock_Attempts::Const as Lock_Attempts,
		Locked::Fn as Locked,
		Open_Set::Fn as Open_Set,
	},
};
