//! # Hosted::Cache::Lock: token-checked advisory cache lock
//!
//! ## Contract
//!
//! - `Lock::Acquire(Dir, Lock_File, Wait, Stale) -> Option<Lock>`: creates
//!   `Dir` if needed, creates `Dir/Lock_File` with `create_new`, writes a
//!   process/sequence token and returns the guard. On contention it steals a
//!   lock older than `Stale`, waits up to `Wait` in 20 ms steps measured on a
//!   local `Hosted::Time::System_Clock::System_Clock` uptime, and returns `None` on
//!   contention, timeout or unwritable cache directory.
//! - `Drop`: removes the lock file only while it still carries this
//!   acquisition's token, so a lock stolen after the stale threshold is never
//!   removed by its original owner.
//!
//! ## Limits
//!
//! - Advisory only; external writers that ignore the lock are not blocked.

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::Duration,
};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The held cache lock; removes its file on drop only while it still carries
/// this acquisition's token.
pub struct Lock {
	At: PathBuf,

	Token: String,
}

impl Lock {
	/// Acquire the per-directory cache lock, waiting at most `Wait`.
	pub fn Acquire(
		Dir: &Path,

		Lock_File: &str,

		Wait: Duration,

		Stale: Duration,
	) -> Option<Lock> {
		std::fs::create_dir_all(Dir).ok()?;

		let At = Dir.join(Lock_File);

		let Clock = crate::Time::System_Clock::System_Clock::New();

		let Deadline = Clock.Uptime() + Wait;

		loop {
			match std::fs::OpenOptions::new()
				.write(true)
				.create_new(true)
				.open(&At)
			{
				Ok(mut File) => {
					let Token = format!(
						"{}\t{}\n",
						std::process::id(),
						NEXT.fetch_add(1, Ordering::Relaxed)
					);

					if std::io::Write::write_all(&mut File, Token.as_bytes())
						.is_err()
					{
						let _ = std::fs::remove_file(&At);

						return None;
					}

					return Some(Lock { At, Token });
				},

				Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
					if std::fs::metadata(&At)
						.ok()
						.and_then(|Meta| Meta.modified().ok())
						.and_then(|Time| {
							crate::Time::System_Clock::System_Clock::System_Time_Now()
								.duration_since(Time)
								.ok()
						})
						.map(|Age| Age >= Stale)
						.unwrap_or(false)
					{
						let _ = std::fs::remove_file(&At);

						continue;
					}

					if Clock.Uptime() >= Deadline {
						return None;
					}

					std::thread::sleep(Duration::from_millis(20));
				},

				Err(_) => return None,
			}
		}
	}
}

impl Drop for Lock {
	fn drop(&mut self) {
		if crate::File::Writes::Same::Fn(&self.At, self.Token.as_bytes()) {
			let _ = std::fs::remove_file(&self.At);
		}
	}
}
