//! # Hosted::FactScan::Store::Prune: keep the cache directory bounded
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: walks
//!   `<Directory>/records`; removes `*.tmp` files older than one hour
//!   (abandoned interrupted writes); when `Max_Bytes > 0` and the `*.json`
//!   records exceed the budget, removes the oldest records (by modification
//!   time, path as tie-break) until the total fits; returns the number of files
//!   removed.
//! - Temporary-file age, lock wait and stale-lock age are measured against the
//!   injected `Clock` (`Wall_Millis` for file ages, `Uptime` for the wait).
//! - `MUST` touch only `*.tmp` and `*.json` files below `<Directory>/records`
//!   plus its own lock file `<Directory>/cache.lock`; a missing records
//!   directory is `Ok(0)` and creates nothing.
//! - `MUST` treat a failed removal as a skipped file, not an error.
//! - `MUST` hold the exclusive cache lock while pruning, so concurrent prunes
//!   serialize across processes; a held lock is refused after a bounded wait.
//!
//! ## Limits
//!
//! - Modification time is the only age signal; a fresh checkout or copy that
//!   rewrites times may evict a still-useful record, which only costs one
//!   recomputation.
//! - `Max_Bytes == 0` disables the budget and only cleans abandoned
//!   temporaries.
//! - Record reads and writes are lock-free: a concurrent reader may miss a
//!   record this prune removes.

/// Age after which a `*.tmp` file is abandoned.
const Temp_Stale:Duration = Duration::from_secs(3600);

/// Bounded wait for the exclusive cache lock before refusing the prune.
const Lock_Wait:Duration = Duration::from_secs(5);

/// Age after which a cache lock is treated as abandoned.
const Lock_Stale:Duration = Duration::from_secs(3600);

/// Prune the cache directory to its byte budget.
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

	let Now_Millis = Clock.Wall_Millis();

	let mut Files:Vec<PathBuf> = Vec::new();

	Collect(&Records, &mut Files);

	let mut Records_Kept:Vec<(PathBuf, u64, u64)> = Vec::new();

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

		let Modified = Meta
			.modified()
			.ok()
			.and_then(|Each| Each.duration_since(UNIX_EPOCH).ok())
			.map(|Each| Each.as_millis() as u64)
			.unwrap_or(0);

		if Name.ends_with(".tmp") {
			let Abandoned =
				Duration::from_millis(Now_Millis.saturating_sub(Modified))

					> Temp_Stale;

			if Abandoned && std::fs::remove_file(&Path).is_ok() {
				Removed += 1;
			}

			continue;
		}

		if Name.ends_with(".json") {
			Records_Kept.push((Path, Meta.len(), Modified));
		}
	}

	if Configuration.Max_Bytes == 0 {
		return Ok(Removed);
	}

	let mut Total:u64 = Records_Kept.iter().map(|(_, Len, _)| *Len).sum();

	if Total <= Configuration.Max_Bytes {
		return Ok(Removed);
	}

	Records_Kept.sort_by(|Left, Right| {
		Left.2.cmp(&Right.2).then_with(|| Left.0.cmp(&Right.0))
	});

	for (Path, Len, _) in Records_Kept {
		if Total <= Configuration.Max_Bytes {
			break;
		}

		if std::fs::remove_file(&Path).is_ok() {
			Total = Total.saturating_sub(Len);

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
	time::{Duration, UNIX_EPOCH},
};

use super::super::super::Time::Clock;
