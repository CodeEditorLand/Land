//! # Hosted::Cache::Lease: advisory per-slot lease guards that refuse eviction
//!
//! ## Contract
//!
//! - `Acquire(Root, Slot, Ttl) -> Option<Guard>`: creates
//!   `<Root>/leases/<Slot>.<pid>.<sequence>.lease` and returns an RAII guard
//!   that removes the file on drop. `None` when the lease directory cannot be
//!   created or written.
//! - `Active(Root, Slot, Ttl) -> bool`: true while any `<Slot>.*.lease` file is
//!   younger than `Ttl` (wall-clock age from
//!   `Hosted::Time::System_Clock::System_Clock::System_Time_Now()`). A zero `Ttl` expires
//!   every lease immediately.
//! - `Sweep(Root, Ttl) -> u64`: removes lease files at least `Ttl` old and
//!   returns the number removed.
//! - `Count(Root) -> u64`: number of lease files currently present.
//! - `Guard::Drop`: removes only this acquisition's file, so a lease taken over
//!   after expiry is never removed by its original owner.
//!
//! ## Limits
//!
//! - Advisory only: a process that ignores leases can still evict an entry;
//!   cooperative eviction (`Manager::Evict`, `Collect`, `Clear`) checks them
//!   under the cache lock.
//! - Leases are liveness hints, not crash-proof reservations; an abandoned
//!   lease expires after `Ttl`.

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::Duration,
};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Directory below the cache root holding lease files.
pub const Directory: &str = "leases";

/// The held lease; removes its file on drop.
pub struct Guard {
	At: PathBuf,
}

/// Acquire one advisory lease on `Slot` under `Root`.
pub fn Acquire(Root: &Path, Slot: &str, _Ttl: Duration) -> Option<Guard> {
	let Directory_Path = Root.join(Directory);

	std::fs::create_dir_all(&Directory_Path).ok()?;

	let At = Directory_Path.join(format!(
		"{Slot}.{}.{}.lease",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	std::fs::write(&At, b"lease\n").ok()?;

	Some(Guard { At })
}

/// Whether any live lease file for `Slot` is younger than `Ttl`.
pub fn Active(Root: &Path, Slot: &str, Ttl: Duration) -> bool {
	if Ttl.is_zero() {
		return false;
	}

	let Prefix = format!("{Slot}.");

	let Ok(Entries) = std::fs::read_dir(Root.join(Directory)) else {
		return false;
	};

	for Entry in Entries.flatten() {
		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if !Name.starts_with(Prefix.as_str()) || !Name.ends_with(".lease") {
			continue;
		}

		if !Expired(&Entry.path(), Ttl) {
			return true;
		}
	}

	false
}

/// Remove every lease file at least `Ttl` old; returns how many were removed.
pub fn Sweep(Root: &Path, Ttl: Duration) -> u64 {
	let Ok(Entries) = std::fs::read_dir(Root.join(Directory)) else {
		return 0;
	};

	let mut Removed = 0u64;

	for Entry in Entries.flatten() {
		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if !Name.ends_with(".lease") {
			continue;
		}

		if Expired(&Entry.path(), Ttl)
			&& std::fs::remove_file(Entry.path()).is_ok()
		{
			Removed += 1;
		}
	}

	Removed
}

/// Number of lease files currently present below `Root/leases`.
pub fn Count(Root: &Path) -> u64 {
	let Ok(Entries) = std::fs::read_dir(Root.join(Directory)) else {
		return 0;
	};

	Entries
		.flatten()
		.filter(|Entry| Entry.file_name().to_string_lossy().ends_with(".lease"))
		.count() as u64
}

/// Whether a lease file is missing or at least `Ttl` old.
fn Expired(At: &Path, Ttl: Duration) -> bool {
	let Ok(Modified) = std::fs::metadata(At).and_then(|Meta| Meta.modified())
	else {
		return true;
	};

	match crate::Time::System_Clock::System_Clock::System_Time_Now().duration_since(Modified)
	{
		Ok(Age) => Age >= Ttl,

		Err(_) => false,
	}
}

impl Drop for Guard {
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.At); }
}
