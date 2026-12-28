//! # Hosted::FactScan::Store::Clear: invalidate every record of one cache
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: walks
//!   `<Directory>/records`; removes every `*.json` record and `*.tmp` file;
//!   returns the number of files removed.
//! - `MUST` hold the exclusive cache lock `<Directory>/cache.lock` while
//!   clearing; a missing records directory is `Ok(0)` and creates nothing.
//! - `MUST` treat a failed removal as a skipped file, not an error.
//! - Lock wait and stale-lock age are measured against the injected `Clock`.
//!
//! ## Limits
//!
//! - Clears every producer's records under the configured directory; keys are
//!   content-addressed, so other producers only pay recomputation.
//! - Empty shard directories are left in place.
//! - Record reads and writes are lock-free: a concurrent reader may miss a
//!   record this clear removes.

/// Bounded wait for the exclusive cache lock before refusing the clear.
const Lock_Wait:Duration = Duration::from_secs(5);

/// Age after which a cache lock is treated as abandoned.
const Lock_Stale:Duration = Duration::from_secs(3600);

/// Remove every record and temporary file below `<Directory>/records`.
pub fn Fn(
	Configuration:&super::super::Configuration::Struct,

	Clock:&dyn Clock,
) -> Result<usize, String> {

	let Records = Configuration.Directory.join(super::super::Record_Directory);

	if !Records.is_dir() {
		return Ok(0);
	}

	let _Guard = super::super::Lock::Exclusive::Fn(
		&Configuration.Directory.join(super::super::Lock_File),

		Lock_Wait,

		Lock_Stale,

		None,

		Clock,
	)?;

	let mut Files:Vec<PathBuf> = Vec::new();

	Collect(&Records, &mut Files);

	let mut Removed = 0usize;

	for Path in Files {
		let Ok(Meta) = std::fs::metadata(&Path) else {
			continue;
		};

		if !Meta.is_file() {
			continue;
		}

		let Name = Path
			.file_name()
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_default();

		if (Name.ends_with(".json") || Name.ends_with(".tmp"))

			&& std::fs::remove_file(&Path).is_ok()

		{
			Removed += 1;
		}
	}

	Ok(Removed)
}

/// Collect every entry below `Dir` into `Out`; unreadable directories are
/// skipped.
fn Collect(Dir:&Path, Out:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect(&Path, Out);
		} else {
			Out.push(Path);
		}
	}
}

use std::{
	path::{Path, PathBuf},
	time::Duration,
};

use super::super::super::Time::Clock;
