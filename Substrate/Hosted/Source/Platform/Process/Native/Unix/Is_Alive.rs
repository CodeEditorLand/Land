//! # Hosted::Platform::Process::Native::Unix::Is_Alive: whether a PID still names a live Unix process

/// Whether `PID` still names a live Unix process.
#[cfg(unix)]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> bool {
	if PID == 0 {
		return false;
	}

	super::Probe_Alive::Fn(PID as i32)
}
