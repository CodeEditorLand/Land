//! # Hosted::Platform::Process::Native::Windows::Observe: read image, command line and creation time for a PID

/// Reads image, command line and creation time for `PID`.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Observed {
	if PID == 0 {
		return Observed::Missing(PID);
	}

	// SAFETY: OpenProcess returns an owned handle or null.
	let Process =
		unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, PID) };

	if Process.is_null() {
		return Observed::Missing(PID);
	}

	let Image = super::Image_Path::Fn(Process);

	let Command_Line = super::Command_Line::Fn(Process);

	let Created_At = super::Creation_Time::Fn(Process);

	// SAFETY: the process handle is valid and not used again.
	unsafe {
		CloseHandle(Process);
	}

	Observed { PID, Image, Command_Line, Created_At }
}

use super::Constants::PROCESS_QUERY_LIMITED_INFORMATION::Const as PROCESS_QUERY_LIMITED_INFORMATION;
use super::Kernel32::{CloseHandle, OpenProcess};
use crate::Platform::Process::Verify::Observed::Struct as Observed;
