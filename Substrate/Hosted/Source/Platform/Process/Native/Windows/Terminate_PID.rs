//! # Hosted::Platform::Process::Native::Windows::Terminate_PID: terminate one process and wait up to one second for it to exit

/// Terminates one process and waits up to one second for it to exit.
#[cfg(windows)]
pub(super) fn Fn(PID: u32) -> bool {
	if PID == 0 || PID == std::process::id() {
		return false;
	}

	// SAFETY: OpenProcess returns an owned handle or null.
	let Process =
		unsafe { OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, PID) };

	if Process.is_null() {
		return false;
	}

	// SAFETY: the handle is valid and owned.
	let Killed = unsafe { TerminateProcess(Process, 1) } != 0;

	if Killed {
		// SAFETY: the handle remains valid until closed below.
		unsafe {
			WaitForSingleObject(Process, 1_000);
		}
	}

	// SAFETY: the handle is valid and not used again.
	unsafe {
		CloseHandle(Process);
	}

	Killed
}

use super::{
	Constants::{
		PROCESS_TERMINATE::Const as PROCESS_TERMINATE,
		SYNCHRONIZE::Const as SYNCHRONIZE,
	},
	Kernel32::{
		CloseHandle,
		OpenProcess,
		TerminateProcess,
		WaitForSingleObject,
	},
};
