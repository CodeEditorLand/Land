//! # Hosted::Platform::Process::Test::Wait_For_Descendants: poll for at least one descendant of a PID to appear in the process snapshot

/// Polls for at least one descendant of `PID` to appear in the process
/// snapshot.
#[cfg(windows)]
pub(super) fn Fn(PID: u32) -> Vec<u32> {
	let Deadline = std::time::Instant::now() + Duration::from_secs(15);

	loop {
		let Descendants = Collect_Descendants(&Process_Rows(), PID);

		if !Descendants.is_empty() || std::time::Instant::now() >= Deadline
		{
			return Descendants;
		}

		std::thread::sleep(Duration::from_millis(100));
	}
}

use std::time::Duration;

use crate::Platform::Process::Native::Collect_Descendants::Fn as Collect_Descendants;

#[cfg(windows)]
use crate::Platform::Process::Native::Windows::Process_Rows::Fn as Process_Rows;
