//! # Hosted::Platform::Process::Native::Observe: read one process identity snapshot

/// Reads one process identity snapshot.
pub fn Fn(PID: u32) -> Observed {
	#[cfg(windows)]
	{
		crate::Platform::Process::Native::Windows::Observe::Fn(PID)
	}

	#[cfg(target_os = "linux")]
	{
		crate::Platform::Process::Native::Unix::Observe::Fn(PID)
	}

	#[cfg(not(any(windows, target_os = "linux")))]
	{
		Observed::Missing(PID)
	}
}

use crate::Platform::Process::Verify::Observed::Struct as Observed;
