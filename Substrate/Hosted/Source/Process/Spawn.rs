//! # Hosted::Process::Spawn: synchronous spawn for live, detached and duplex children
//!
//! ## Contract
//!
//! - `Build_Command(&Specification)` is the one command builder for both
//!   `Run::Await` and `Spawn::Live`: program, arguments, working directory,
//!   environment, stdin/stdout/stderr mapping, Windows hidden console and Unix
//!   process group are applied in one place.
//! - `Creation_Flags(HideConsole) -> u32` returns `CREATE_NO_WINDOW` on Windows
//!   when hiding is requested and zero on every other platform or when the
//!   console is not hidden.
//! - `Live(&Specification, Ownership, Option<&Cancellation>) -> Result<Child, Error>`:
//!   synchronously spawns the direct child, reports a spawn failure immediately
//!   as `Error::Spawn`, attaches a `Platform::Process::Lease` under the
//!   requested ownership and registers it in the named `Registry` (owned leases
//!   are killed with the tree on drop, cancellation, timeout or host exit;
//!   detached leases are never signalled), arms an optional timeout/cancellation
//!   watcher on a `Hosted::Execution` background lane, and returns the `Child`.
//!   Arming the watcher requires a current Tokio runtime; without one the spawn
//!   is cleaned up and `Error::Runtime` is returned.
//! - `Detached(&Specification) -> Result<(), Error>`: spawn-and-forget form for
//!   a detached child; spawn failure is reported synchronously and the detached
//!   handle is dropped immediately so the child outlives the caller.
//!
//! ## Limits
//!
//! - `Live` and `Detached` never block for the child to exit. `Run::Await`
//!   remains the run-to-completion owner for one-shot probes, bounded capture
//!   and timeout settlement.
//! - A detached child is never signalled by this module even when its
//!   `Specification` carries a timeout or cancellation token.
//! - `Stdin::Bytes` is exposed as a piped stdin on a live child because the
//!   live caller owns the write end; one-shot writing stays with `Run::Await`.
//! - `Specification::New` defaults remain null stdin and captured
//!   stdout/stderr; a caller migrating a child that previously inherited stdio
//!   sets `Stdin::Inherit`, `Output::Inherit` or `Output::Null` explicitly.

/// Returns the Windows creation flags applied for `HideConsole`.
pub fn Creation_Flags(HideConsole:bool) -> u32 {
	#[cfg(windows)]
	{
		if HideConsole {
			super::Terminate::CREATE_NO_WINDOW
		} else {
			0
		}
	}

	#[cfg(not(windows))]
	{
		let _ = HideConsole;

		0
	}
}

/// Builds the one `std::process::Command` shared by `Run` and `Spawn`.
pub(crate) fn Build_Command(
	Specification:&Specification,
) -> std::process::Command {
	let mut Command = std::process::Command::new(&Specification.Program);

	Command
		.args(&Specification.Arguments)
		.stdin(Stdio_From_Stdin(&Specification.Stdin))
		.stdout(Stdio_Of(&Specification.Stdout))
		.stderr(Stdio_Of(&Specification.Stderr));

	if let Some(Directory) = &Specification.WorkingDirectory {
		Command.current_dir(Directory);
	}

	if Specification.ClearEnvironment {
		Command.env_clear();
	}

	Command.envs(
		Specification
			.Environment
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str())),
	);

	#[cfg(windows)]
	{
		use std::os::windows::process::CommandExt;

		let Flags = Creation_Flags(Specification.HideConsole);

		if Flags != 0 {
			Command.creation_flags(Flags);
		}
	}

	#[cfg(unix)]
	{
		use std::os::unix::process::CommandExt;

		Command.process_group(0);
	}

	Command
}

/// Maps a stdin mode to `Stdio`.
pub(crate) fn Stdio_From_Stdin(Mode:&Stdin) -> Stdio {
	match Mode {
		Stdin::Null => Stdio::null(),

		Stdin::Inherit => Stdio::inherit(),

		Stdin::Bytes(_) | Stdin::Piped => Stdio::piped(),
	}
}

/// Maps an output mode to `Stdio`.
pub(crate) fn Stdio_Of(Mode:&Output) -> Stdio {
	match Mode {
		Output::Inherit => Stdio::inherit(),

		Output::Null => Stdio::null(),

		_ => Stdio::piped(),
	}
}

/// Synchronously spawns one live child under `Ownership`.
pub fn Live(
	Specification:&Specification,

	Ownership:Policy,

	Cancel:Option<&Cancellation>,
) -> Result<Child, Error> {
	let Started = Instant::now();

	let mut Command = Build_Command(Specification);

	let Process = Command.spawn().map_err(|Cause| Error::Spawn {
		Program:Specification.Program.display().to_string(),

		Message:Cause.to_string(),
	})?;

	Child::Adopt(Process, Specification, Ownership, Started, Cancel)
}

/// Spawns a detached child and immediately drops its handle.
pub fn Detached(Specification:&Specification) -> Result<(), Error> {
	let Child = Live(Specification, Policy::Detached, None)?;

	drop(Child);

	Ok(())
}

use std::{
	process::Stdio,
	time::Instant,
};

use super::{
	Cancellation,
	Child,
	Error,
	Output,
	Specification,
	Stdin,
};
use crate::Platform::Process::Policy;
