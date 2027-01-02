//! # Hosted::Platform::Process::Sweep::Sweep_Candidate: one listener candidate examined by Sweep_Listener

/// One listener candidate examined by `Sweep_Listener`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Listening process ID.
	pub PID: u32,

	/// Observed executable path or basename, when readable.
	pub Image: Option<String>,

	/// Ownership decision.
	pub Verdict: Verdict,

	/// Whether termination was issued and the process was no longer alive.
	pub Terminated: bool,
}

use crate::Platform::Process::Verify::Verdict::Enum as Verdict;
