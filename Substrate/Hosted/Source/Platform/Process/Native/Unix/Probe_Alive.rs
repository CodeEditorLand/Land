//! # Hosted::Platform::Process::Native::Unix::Probe_Alive: probe a Unix PID or negative process-group ID with signal 0

/// Probes a Unix PID or negative process-group ID with signal `0`.
#[cfg(unix)]
pub(in crate::Platform::Process) fn Fn(Target: i32) -> bool {
	// SAFETY: signal 0 only probes existence of a plain integer target.
	if unsafe { libc::kill(Target, 0) } == 0 {
		return true;
	}

	let Error = std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);

	super::Is_Alive_From_Error::Fn(Error)
}
