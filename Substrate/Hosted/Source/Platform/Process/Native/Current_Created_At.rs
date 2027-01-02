//! # Hosted::Platform::Process::Native::Current_Created_At: this process's creation time in epoch milliseconds

/// This process's creation time in epoch milliseconds.
pub fn Fn() -> Option<u64> {
	#[cfg(windows)]
	{
		crate::Platform::Process::Native::Windows::Current_Created_At::Fn()
	}

	#[cfg(target_os = "linux")]
	{
		crate::Platform::Process::Native::Unix::Process_Created_At::Fn(
			std::process::id(),
		)
	}

	#[cfg(not(any(windows, target_os = "linux")))]
	{
		None
	}
}
