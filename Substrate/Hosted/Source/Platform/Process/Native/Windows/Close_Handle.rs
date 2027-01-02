//! # Hosted::Platform::Process::Native::Windows::Close_Handle: close one raw handle when non-zero

/// Closes one raw handle when non-zero.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(Handle: usize) {
	if Handle != 0 {
		// SAFETY: the handle is an owned job or snapshot handle closed once.
		unsafe {
			CloseHandle(Handle as *mut std::ffi::c_void);
		}
	}
}

use super::Kernel32::CloseHandle;
