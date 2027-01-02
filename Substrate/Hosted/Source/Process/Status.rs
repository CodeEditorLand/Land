//! # Hosted::Process::Status::Status: why one process run settled
//!
//! ## Contract
//!
//! - `Exited`: the direct child ended on its own; `ExitCode` carries the code.
//! - `TimedOut`: the total deadline passed and the runner terminated the tree.
//! - `Cancelled`: the cancellation token fired and the runner terminated the
//!   tree.
//!
//! ## Limits
//!
//! - Cancellation has priority over the deadline when both are ready in the
//!   same poll, matching the Reactor operation outcome priority.

/// Settlement class of one process run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
	/// The child ended on its own.
	Exited,

	/// The total deadline passed.
	TimedOut,

	/// The cancellation token fired.
	Cancelled,
}
