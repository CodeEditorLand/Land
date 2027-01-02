//! # Hosted::Platform::Process::Native::Windows::Terminate_Job: terminate every process in the job with exit code 1

/// Terminates every process in the job with exit code 1.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(Handle: usize) {
	if Handle != 0 {
		// SAFETY: the handle is an owned job object.
		unsafe {
			TerminateJobObject(Handle as *mut std::ffi::c_void, 1);
		}
	}
}

use super::Kernel32::TerminateJobObject;
