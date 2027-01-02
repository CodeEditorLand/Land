//! # Hosted::Platform::Process::Verify::Verdict: the ownership decision for one observed process

/// The ownership decision for one observed process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Matches every verified-owner check and may be terminated.
	Stale,

	/// The observed PID is the host process itself.
	Self_Process,

	/// A required identity field is missing or the expected description is
	/// empty; the process must be left running.
	Unverified,

	/// The executable basename does not match the expected image.
	Foreign_Image,

	/// The command line does not contain every required fragment.
	Foreign_Command_Line,

	/// The process was created at or after the creation-time bound, so it is
	/// not older than the host that wants to sweep it.
	Newer_Than_Bound,
}

pub mod Is_Stale;

pub mod Label;
