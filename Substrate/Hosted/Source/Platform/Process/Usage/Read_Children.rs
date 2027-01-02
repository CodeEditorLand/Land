//! # Hosted::Platform::Process::Usage::Read_Children: read aggregate reaped-child usage
//!
//! ## Contract
//!
//! - `Fn() -> Struct::Struct`: returns the aggregate CPU time and peak resident
//!   memory of reaped child processes when the platform exposes it (Unix
//!   `getrusage(RUSAGE_CHILDREN)`; `None` fields where no process-wide aggregate
//!   exists).
//!
//! ## Limits
//!
//! - CPU is cumulative across reaped children; the peak is the high-water mark of
//!   any reaped child, not a sum across concurrent children. Windows has no
//!   process-wide child aggregate without a job handle, so both fields are `None`
//!   there; `Read_Job::Fn` and `Wait_Child::Fn` read a specific job instead.

/// Read the aggregate usage of reaped child processes.
pub fn Fn() -> super::Struct::Struct {
	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		super::Platform::Unix_Read_Which(libc::RUSAGE_CHILDREN)
	}

	#[cfg(not(all(unix, not(target_family = "wasm"))))]
	{
		super::Struct::Struct::default()
	}
}
