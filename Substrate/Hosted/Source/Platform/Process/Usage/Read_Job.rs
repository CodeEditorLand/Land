//! # Hosted::Platform::Process::Usage::Read_Job: read aggregate usage of one Windows job
//!
//! ## Contract
//!
//! - `Fn(Job: usize) -> Struct::Struct`: Windows only; returns the aggregate CPU
//!   time and peak working set of every process assigned to the job object,
//!   including terminated descendants; `None` fields when the job handle is zero
//!   or the query fails.
//!
//! ## Limits
//!
//! - Reads only a specific job; process-wide child usage on Windows stays absent.

/// Read the aggregate usage accounted to one Windows job object.
#[cfg(windows)]
pub(crate) fn Fn(Job: usize) -> super::Struct::Struct {
	super::Platform::Windows_Read_Job(Job)
}
