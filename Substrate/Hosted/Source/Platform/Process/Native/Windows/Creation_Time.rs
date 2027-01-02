//! # Hosted::Platform::Process::Native::Windows::Creation_Time: read the creation time of an open process as epoch milliseconds

/// Reads the creation time of an open process as epoch milliseconds.
#[cfg(windows)]
pub(super) fn Fn(Process: *mut std::ffi::c_void) -> Option<u64> {
	let mut Creation = File_Time::default();

	let mut Exit = File_Time::default();

	let mut Kernel = File_Time::default();

	let mut User = File_Time::default();

	// SAFETY: all four out pointers reference valid FILETIME values.
	let Succeeded = unsafe {
		GetProcessTimes(
			Process,
			&mut Creation,
			&mut Exit,
			&mut Kernel,
			&mut User,
		)
	};

	if Succeeded == 0 {
		return None;
	}

	let Raw = ((Creation.dwHighDateTime as u64) << 32)
		| Creation.dwLowDateTime as u64;

	File_Time_To_Unix_Millis(Raw)
}

use super::Kernel32::GetProcessTimes;
use super::Types::File_Time::Struct as File_Time;
use crate::Platform::Process::Native::File_Time_To_Unix_Millis::Fn as File_Time_To_Unix_Millis;
