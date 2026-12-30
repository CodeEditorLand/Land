//! # Hosted::Cache::Sweep_Temps: remove stale cache temp files
//!
//! ## Contract
//!
//! - `Fn(Dir, Prefix, Grace) -> u64`: removes files directly inside `Dir` whose
//!   names start with `Prefix` and whose modification age is at least `Grace`;
//!   returns the number removed. The modification age is measured against
//!   `Hosted::Time::System_Clock::System_Time_Now()`. An unreadable directory
//!   removes nothing.
//!
//! ## Limits
//!
//! - Must be called with the cache lock held; a younger temp file may belong to
//!   a writer whose lock was stolen and is left alone.

use std::{path::Path, time::Duration};

/// Remove leftover temp files with `Prefix` older than `Grace`.
pub fn Fn(Dir:&Path, Prefix:&str, Grace:Duration) -> u64 {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return 0;
	};

	let mut Removed = 0u64;

	for Entry in Entries.flatten() {
		if !Entry.file_name().to_string_lossy().starts_with(Prefix) {
			continue;
		}

		if Older_Than(&Entry.path(), Grace)

			&& std::fs::remove_file(Entry.path()).is_ok()

		{
			Removed += 1;
		}
	}

	Removed
}

/// Whether `At` exists and was last modified at least `Grace` ago.
fn Older_Than(At:&Path, Grace:Duration) -> bool {

	std::fs::metadata(At)
		.ok()
		.and_then(|Meta| Meta.modified().ok())
		.and_then(|Time| {
			crate::Time::System_Clock::System_Time_Now()
				.duration_since(Time)
				.ok()
		})
		.map(|Age| Age >= Grace)
		.unwrap_or(false)
}
