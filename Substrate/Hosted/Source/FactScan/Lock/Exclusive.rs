//! # Hosted::FactScan::Lock::Exclusive: take one exclusive cache lock
//!
//! ## Contract
//!
//! - `Fn(Path, Wait, Stale, Cancel) -> Result<Guard, String>`: takes the lock
//!   or returns a refusal naming `Path`.
//! - `Guard`: the RAII ownership token; `Drop` removes `Path`.
//!
//! ## Limits
//!
//! - Polls every 25 ms while another live holder owns the lock.
//! - Uses the lock file's modification time as the age signal.

use std::{
	fs::OpenOptions,
	io::Write as _,
	path::{Path, PathBuf},
	sync::atomic::{AtomicBool, Ordering},
	time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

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
) -> Result<Guard, String> {
	if let Some(Parent) = Path.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!("cache lock directory {}: {Why}", Parent.display())
			})?;
		}
	}

	let Deadline = Instant::now() + Wait;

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
					SystemTime::now()
						.duration_since(UNIX_EPOCH)
						.map(|Each| Each.as_secs())
						.unwrap_or(0)
				);

				return Ok(Guard { Path:Path.to_path_buf() });
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				let Is_Stale = std::fs::metadata(Path)
					.ok()
					.and_then(|Meta| Meta.modified().ok())
					.and_then(|Modified| Modified.elapsed().ok())
					.is_some_and(|Elapsed| Elapsed > Stale);

				if Is_Stale {
					let _ = std::fs::remove_file(Path);

					continue;
				}

				if Instant::now() >= Deadline {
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
