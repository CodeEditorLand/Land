//! # Hosted::Platform::Process::Native::Windows::Current_Created_At: creation time of this process

/// Creation time of this process.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn() -> Option<u64> {
	// SAFETY: GetCurrentProcess returns a valid pseudo handle for this process.
	let Current = unsafe { GetCurrentProcess() };

	super::Creation_Time::Fn(Current)
}

use super::Kernel32::GetCurrentProcess;
