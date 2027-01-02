//! # Hosted::Platform::Process::Usage::Wait_Child: wait for one child and return its usage
//!
//! ## Contract
//!
//! - `Fn(&mut Child) -> io::Result<(ExitStatus, Struct::Struct)>`: waits for one
//!   child and returns its exit status unchanged plus the child usage the platform
//!   exposes: Windows attaches a temporary owned job lease and reads job
//!   accounting (falling back to the child handle), Unix takes a `Read_Children::Fn`
//!   snapshot around the wait, and other targets return `None` fields.
//!
//! ## Limits
//!
//! - An unavailable usage reading yields `None` fields; the wait result is never
//!   changed by usage measurement.

/// Wait for one child process and return its exit status plus exposed usage.
#[cfg(not(target_family = "wasm"))]
pub fn Fn(
	Process: &mut std::process::Child,
) -> std::io::Result<(std::process::ExitStatus, super::Struct::Struct)> {
	#[cfg(windows)]
	{
		super::Platform::Windows_Wait_Child(Process)
	}

	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		let Before = super::Read_Children::Fn();

		let Status = Process.wait()?;

		let After = super::Read_Children::Fn();

		Ok((Status, super::Subtract::Fn(Before, After)))
	}

	#[cfg(not(any(windows, all(unix, not(target_family = "wasm")))))]
	{
		let Status = Process.wait()?;

		Ok((Status, super::Struct::Struct::default()))
	}
}
