//! # Hosted::Platform::Process::Verify::Observed: one observed process identity snapshot

/// One observed process identity; `None` fields could not be queried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Process ID the identity was read for.
	pub PID: u32,

	/// Executable path or basename reported by the OS.
	pub Image: Option<String>,

	/// Full command line reported by the OS.
	pub Command_Line: Option<String>,

	/// Creation time in epoch milliseconds.
	pub Created_At: Option<u64>,
}

pub mod Missing;
