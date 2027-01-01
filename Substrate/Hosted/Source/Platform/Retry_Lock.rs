//! # Hosted::Platform::Retry_Lock: bounded retry for transient filesystem locks
//!
//! ## Contract
//!
//! - `Policy`: `Attempts` total tries (at least one), `Initial` first delay and
//!   `Maximum` delay ceiling; `Default` is 13 attempts, 25 ms initial and 200
//!   ms maximum, matching Maintain's historical Windows mapping-lock write.
//! - `Fn(<Operation>, <Transient>, <Policy>) -> Result<T, E>`: runs
//!   `Operation`, returns the first success, retries only while
//!   `Transient(&Error)` is true and attempts remain, and returns the final
//!   error unchanged. Delays come from `Hosted::Backoff::Exponential::Fn` and
//!   sleep the calling thread.
//! - `Is_Transient(<io::Error>) -> bool`: true for `Interrupted`, `WouldBlock`,
//!   Windows raw OS errors `5` (access denied / mapping lock), `32` (sharing
//!   violation), `33` (lock violation) and `1224` (user-mapped file), and Unix
//!   `EBUSY` (`16`) and `ETXTBSY` (`26`). Every other error is permanent.
//! - `Write(<Path>, <Bytes>) -> io::Result<()>` and `Rename(<From>, <To>) ->
//!   io::Result<()>`: `std::fs::write` / `rename` under `Is_Transient` and the
//!   default policy.
//!
//! ## Limits
//!
//! - Synchronous only: the calling thread sleeps between attempts. Async or
//!   actor callers must schedule their own timers instead.
//! - Bounded and deterministic: no jitter, no infinite retry, no file locking
//!   of its own and no classification beyond OS error codes/kinds. A permanent
//!   permission error on Unix is never retried.

/// Bounds for one transient-lock retry operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Total attempts, including the first; values below one run once.
	pub Attempts: u32,

	/// Delay after the first failed attempt.
	pub Initial: Duration,

	/// Ceiling for the doubled delay.
	pub Maximum: Duration,
}

impl Default for Policy {
	fn default() -> Self {
		Self {
			Attempts: 13,

			Initial: Duration::from_millis(25),

			Maximum: Duration::from_millis(200),
		}
	}
}

/// Runs `Operation`, retrying only errors `Transient` accepts.
pub fn Fn<T, E>(
	mut Operation: impl FnMut() -> Result<T, E>,

	Transient: impl Fn(&E) -> bool,

	Policy: Policy,
) -> Result<T, E> {
	let Total = Policy.Attempts.max(1);

	let mut Attempt = 0u32;

	loop {
		match Operation() {
			Ok(Value) => return Ok(Value),

			Err(Error) => {
				if Attempt + 1 >= Total || !Transient(&Error) {
					return Err(Error);
				}

				let Delay = crate::Backoff::Exponential::Fn(
					Attempt,
					Policy.Initial,
					Policy.Maximum,
				);

				if !Delay.is_zero() {
					std::thread::sleep(Delay);
				}

				Attempt += 1;
			},
		}
	}
}

/// Whether `Error` is a transient sharing, mapping or busy lock error.
pub fn Is_Transient(Error: &std::io::Error) -> bool {
	if matches!(
		Error.kind(),
		std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock
	) {
		return true;
	}

	match Error.raw_os_error() {
		#[cfg(windows)]
		Some(5 | 32 | 33 | 1224) => true,

		#[cfg(unix)]
		Some(16 | 26) => true,

		_ => false,
	}
}

/// Writes `Bytes` to `At`, retrying transient mapping/sharing locks.
pub fn Write(At: &Path, Bytes: &[u8]) -> std::io::Result<()> {
	Fn(|| std::fs::write(At, Bytes), Is_Transient, Policy::default())
}

/// Renames `From` to `To`, retrying transient mapping/sharing locks.
pub fn Rename(From: &Path, To: &Path) -> std::io::Result<()> {
	Fn(|| std::fs::rename(From, To), Is_Transient, Policy::default())
}

use std::{path::Path, time::Duration};
