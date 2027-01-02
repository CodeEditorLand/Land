//! # Hosted::Platform::Process::Usage::Read: read one own-process usage snapshot
//!
//! ## Contract
//!
//! - `Fn() -> Struct::Struct`: reads the calling process's accumulated CPU time
//!   (user plus kernel, whole milliseconds) and peak resident memory (bytes) from
//!   Windows `GetProcessTimes`/`K32GetProcessMemoryInfo` or Unix
//!   `getrusage(RUSAGE_SELF)`; unsupported targets return `None` fields.
//!
//! ## Limits
//!
//! - Own process only; child usage lives in `Read_Children::Fn`, `Read_Job::Fn`
//!   and `Wait_Child::Fn`.

/// Read one own-process usage snapshot.
pub fn Fn() -> super::Struct::Struct {
	#[cfg(windows)]
	{
		super::Platform::Windows_Read()
	}

	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		super::Platform::Unix_Read()
	}

	#[cfg(not(any(windows, all(unix, not(target_family = "wasm")))))]
	{
		super::Struct::Struct::default()
	}
}
