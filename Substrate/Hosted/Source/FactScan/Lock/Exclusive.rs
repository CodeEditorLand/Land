//! # Hosted::FactScan::Lock::Exclusive: take one exclusive cache lock
//!
//! ## Contract
//!
//! - `Fn(Path, Wait, Stale, Cancel, Clock) -> Result<Guard, String>`: takes the
//!   lock or returns a refusal naming `Path`. `Wait` and `Stale` are measured
//!   against the injected `Clock`: the wait uses monotonic `Uptime`, the lock
//!   age uses `Wall_Nanos` against the lock file's modification time.
//! - An existing lock whose recorded `pid=<pid>` is a valid non-zero PID that
//!   `Hosted::Platform::Process::Is_Alive` reports dead is removed and retried
//!   immediately, regardless of its modification time. Unparseable or foreign
//!   lock content (including a missing or zero PID) keeps the modification-time
//!   age fallback against `Stale`.
//! - `Guard`: the RAII ownership token; `Drop` removes `Path`.
//!
//! ## Limits
//!
//! - Polls every 25 ms while another live holder owns the lock; callers pass
//!   `System_Clock::New()` in production and `Manual_Clock` in deterministic
//!   tests (a zero wait refuses immediately without sleeping).
//! - Uses the lock file's modification time as the age signal.
//! - Liveness is delegated to `Hosted::Platform::Process::Is_Alive`: a PID
//!   that has been reused by a newer process is conservatively treated as a
//!   live holder, so only the modification-time fallback can take it over.

/// One held exclusive lock; removes its file on drop.
pub struct Guard {
	Path:PathBuf,
}

impl Drop for Guard {
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.Path); }
}

/// Take the exclusive lock at `Path`, waiting up to `Wait` and taking over a
/// lock older than `Stale`.
pub fn Fn(
	Path:&Path,

	Wait:Duration,

	Stale:Duration,

	Cancel:Option<&AtomicBool>,

	Clock:&dyn Clock,
) -> Result<Guard, String> {
	if let Some(Parent) = Path.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!("cache lock directory {}: {Why}", Parent.display())
			})?;
		}
	}

	let Deadline = Clock.Uptime() + Wait;

	loop {
		if Cancel.is_some_and(|Flag| Flag.load(Ordering::Relaxed)) {
			return Err(format!(
				"cache lock wait cancelled for {}",
				Path.display()
			));
		}

		match OpenOptions::new().write(true).create_new(true).open(Path) {
			Ok(mut File) => {
				let _ = writeln!(
					File,
					"pid={} at={}",
					std::process::id(),
					Clock.Wall_Seconds()
				);

				return Ok(Guard { Path:Path.to_path_buf() });
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				if Has_Dead_Holder(Path) {
					let _ = std::fs::remove_file(Path);

					continue;
				}

				let Modified_Nanos = std::fs::metadata(Path)
					.ok()
					.and_then(|Meta| Meta.modified().ok())
					.and_then(|Modified| {
						Modified.duration_since(UNIX_EPOCH).ok()
					})
					.map(|Each| Each.as_nanos());

				let Is_Stale = Modified_Nanos.is_some_and(|Modified| {
					Clock.Wall_Nanos().saturating_sub(Modified)
						> Stale.as_nanos()
				});

				if Is_Stale {
					let _ = std::fs::remove_file(Path);

					continue;
				}

				if Clock.Expired(Deadline) {
					return Err(format!(
						"cache lock {} is held by another run",
						Path.display()
					));
				}

				std::thread::sleep(Duration::from_millis(25));
			},

			Err(Why) => {
				return Err(format!("cache lock {}: {Why}", Path.display()));
			},
		}
	}
}

/// Whether the lock file records a non-zero PID that is no longer alive.
///
/// Unreadable, non-UTF-8 and unparseable lock content is not a dead holder:
/// the caller keeps the modification-time age fallback for those locks.
fn Has_Dead_Holder(Path:&Path) -> bool {
	let Ok(Text) = std::fs::read_to_string(Path) else {
		return false;
	};

	let Some(PID) = Parse_PID(&Text) else {
		return false;
	};

	!crate::Platform::Process::Is_Alive(PID)
}

/// Parses the non-zero `pid=<pid>` field written into a lock file.
fn Parse_PID(Text:&str) -> Option<u32> {
	Text.split_whitespace()
		.find_map(|Token| Token.strip_prefix("pid="))
		.and_then(|Value| Value.parse::<u32>().ok())
		.filter(|PID| *PID != 0)
}

use std::{
	fs::OpenOptions,
	io::Write as _,
	path::{Path, PathBuf},
	sync::atomic::{AtomicBool, Ordering},
	time::{Duration, UNIX_EPOCH},
};

use super::super::super::Time::Clock;
