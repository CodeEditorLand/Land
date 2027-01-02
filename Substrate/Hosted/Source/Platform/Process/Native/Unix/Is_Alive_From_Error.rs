//! # Hosted::Platform::Process::Native::Unix::Is_Alive_From_Error: map a failed Unix kill(..., 0) probe error to liveness

/// Maps a failed Unix `kill(..., 0)` probe error to liveness.
///
/// `EPERM` means the target exists but belongs to another user and is alive;
/// `ESRCH` means no such process or process group and is dead; any other error
/// leaves liveness unknown and is conservatively reported alive.
#[cfg(unix)]
pub fn Fn(Error: i32) -> bool {
	if Error == libc::EPERM {
		return true;
	}

	if Error == libc::ESRCH {
		return false;
	}

	true
}
