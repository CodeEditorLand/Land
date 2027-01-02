//! # Hosted::Platform::Process::Native::Is_Alive: whether a PID still names a live process

/// Whether `PID` still names a live process.
///
/// PID `0` is never alive. On Unix `kill(PID, 0)` success and `EPERM` mean
/// alive (the process exists, possibly owned by another user), `ESRCH` means
/// dead, and any other probe error is conservatively alive/unknown. Windows
/// treats `OpenProcess` `ERROR_ACCESS_DENIED` as alive and an exited handle as
/// dead.
pub fn Fn(PID: u32) -> bool {
	if PID == 0 {
		return false;
	}

	#[cfg(windows)]
	{
		crate::Platform::Process::Native::Windows::Is_Alive::Fn(PID)
	}

	#[cfg(unix)]
	{
		crate::Platform::Process::Native::Unix::Is_Alive::Fn(PID)
	}

	#[cfg(not(any(windows, unix)))]
	{
		false
	}
}
