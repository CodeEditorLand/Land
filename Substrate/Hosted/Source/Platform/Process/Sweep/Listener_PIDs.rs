//! # Hosted::Platform::Process::Sweep::Listener_PIDs: the PIDs listening on a TCP port

/// The PIDs listening on TCP `Port`.
pub fn Fn(Port: u16) -> Vec<u32> {
	#[cfg(windows)]
	{
		crate::Platform::Process::Native::Windows::Listener_PIDs::Fn(
			Port,
		)
	}

	#[cfg(target_os = "linux")]
	{
		crate::Platform::Process::Native::Unix::Listener_PIDs::Fn(Port)
	}

	#[cfg(not(any(windows, target_os = "linux")))]
	{
		let _ = Port;

		Vec::new()
	}
}
