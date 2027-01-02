//! # Hosted::Process::Outcome::Outcome: structured settlement of one child command
//!
//! ## Contract
//!
//! - `Status`: why the runner settled - `Exited`, `TimedOut` or `Cancelled`.
//! - `ExitCode`: the child's exit code when the operating system reported one;
//!   `None` when the child died by signal (Unix) or no code exists.
//! - `Success`: `true` only for `Status::Exited` with `ExitCode == Some(0)`.
//! - `Stdout` / `Stderr`: bounded `Capture` values (`Inherit`, `Null`,
//!   `Discard` and `Stream` streams leave the capture empty while `Total` still
//!   counts bytes read from piped streams).
//! - `InputError`: why writing `Stdin::Bytes` failed, if it did; a broken pipe
//!   after the child stopped reading is reported here, not as `Error`.
//! - `Elapsed`: wall time from before spawn until settlement and reader drain.
//! - `Usage`: aggregate child CPU time and peak working set observed for the
//!   run through the shared `Hosted::Platform::Process::Usage` owner (Windows
//!   job accounting, Unix reaped-child delta); unsupported fields are `None`
//!   and live-child settlement leaves them `None`.
//!
//! ## Limits
//!
//! - The outcome never contains the raw `ExitStatus`; callers that need the
//!   platform-specific status detail keep their own `std` handle.

/// Structured result of one process run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
	/// Why the runner settled.
	pub Status: Status,

	/// The reported exit code, when one exists.
	pub ExitCode: Option<i32>,

	/// Only `Status::Exited` with code `0`.
	pub Success: bool,

	/// Bounded stdout capture.
	pub Stdout: Capture,

	/// Bounded stderr capture.
	pub Stderr: Capture,

	/// Why writing `Stdin::Bytes` failed, if it did.
	pub InputError: Option<String>,

	/// Wall time from before spawn until settlement and drain.
	pub Elapsed: Duration,

	/// Aggregate child usage observed for the run, when the platform exposes
	/// it.
	pub Usage: crate::Platform::Process::Usage::Struct::Struct,
}

impl Outcome {
	/// Whether the child exited normally with code `0`.
	pub fn Is_Success(&self) -> bool { self.Success }
}

use std::time::Duration;

use super::{Capture::Capture, Status::Status};
