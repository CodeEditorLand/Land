//! # Hosted::Platform::Process::Native::Windows::Last_Error: the calling thread's last Windows error code

/// The calling thread's last Windows error code.
#[cfg(windows)]
pub(super) fn Fn() -> u32 {
	// SAFETY: GetLastError reads thread-local state and has no preconditions.
	unsafe { GetLastError() }
}

use super::Kernel32::GetLastError;
