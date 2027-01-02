//! # Hosted::Platform::Process::Native::Terminate_Tree: terminate the process tree rooted at a PID

/// Terminates the process tree rooted at `PID`, returning how many processes
/// were signalled. PID `0` and the current process are refused.
pub fn Fn(PID: u32, Grace: Duration) -> usize {
	if PID == 0 || PID == std::process::id() {
		return 0;
	}

	#[cfg(windows)]
	{
		let _ = Grace;

		crate::Platform::Process::Native::Windows::Terminate_Tree::Fn(
			PID,
		)
	}

	#[cfg(unix)]
	{
		crate::Platform::Process::Native::Unix::Terminate_Tree::Fn(
			PID,
			Grace,
		)
	}

	#[cfg(not(any(windows, unix)))]
	{
		let _ = (PID, Grace);

		0
	}
}

use std::time::Duration;
