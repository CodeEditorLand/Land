//! # Hosted::Platform::Process::Native::Windows::Is_Alive: whether an open process is still running

/// Whether an open process is still running.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> bool {
	// SAFETY: OpenProcess returns an owned handle or null.
	let Process = unsafe {
		OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, 0, PID)
	};

	if Process.is_null() {
		return super::Last_Error::Fn() == ERROR_ACCESS_DENIED;
	}

	// SAFETY: the handle is valid and owned.
	let Wait = unsafe { WaitForSingleObject(Process, 0) };

	// SAFETY: the handle is valid and not used again.
	unsafe {
		CloseHandle(Process);
	}

	Wait == WAIT_TIMEOUT
}

use super::{
	Constants::{
		ERROR_ACCESS_DENIED::Const as ERROR_ACCESS_DENIED,
		PROCESS_QUERY_LIMITED_INFORMATION::Const as PROCESS_QUERY_LIMITED_INFORMATION,
		SYNCHRONIZE::Const as SYNCHRONIZE,
		WAIT_TIMEOUT::Const as WAIT_TIMEOUT,
	},
	Kernel32::{CloseHandle, OpenProcess, WaitForSingleObject},
};
