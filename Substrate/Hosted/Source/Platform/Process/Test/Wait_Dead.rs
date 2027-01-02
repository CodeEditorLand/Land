//! # Hosted::Platform::Process::Test::Wait_Dead: wait for a PID to die within five seconds

/// Waits up to five seconds for `PID` to report dead.
#[cfg(windows)]
pub(super) fn Fn(PID: u32) -> bool {
	let Deadline = std::time::Instant::now() + Duration::from_secs(5);

	loop {
		if !Is_Alive(PID) {
			return true;
		}

		if std::time::Instant::now() >= Deadline {
			return false;
		}

		std::thread::sleep(Duration::from_millis(25));
	}
}

use std::time::Duration;

use crate::Platform::Process::Native::Is_Alive::Fn as Is_Alive;
