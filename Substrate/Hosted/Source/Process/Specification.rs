//! # Hosted::Process::Specification::Specification: one command and every bound the runner applies
//!
//! ## Contract
//!
//! - `New(Program)` starts from the safe defaults: no arguments, inherited
//!   working directory and environment, null stdin, captured stdout/stderr, no
//!   deadline, a 1 MiB per-stream capture limit, a 250 ms kill grace, a hidden
//!   console on Windows, its own Unix process group, no memory limit,
//!   parent-death signal, macOS sandbox profile or owned-lease Windows job
//!   restrictions (`Ownership_Limits` empty). `Stdin` may be set to
//!   `Null`, `Inherit`, `Bytes` (written to a piped stdin and then closed) or
//!   `Piped` (piped and kept open, nothing written).
//! - `With_Arguments`, `With_WorkingDirectory`, `With_Environment`,
//!   `With_Stdin`, `With_Stdout`, `With_Stderr`, `With_Timeout`,
//!   `With_OutputLimit`, `With_Process_Group`, `With_Memory_Limit`,
//!   `With_Parent_Death_Signal`, `With_Sandbox_Profile` and
//!   `With_Ownership_Limits` return the specification with that field replaced.
//! - `Process_Group` (default `true`) makes the Unix command builder call
//!   `process_group(0)`; `Memory_Limit_Bytes` applies `RLIMIT_AS` in the child
//!   before `exec` on Unix; `Parent_Death_Signal` applies
//!   `PR_SET_PDEATHSIG(SIGKILL)` on Linux/Android; `Sandbox_Profile` makes the
//!   macOS command builder wrap the program in `/usr/bin/sandbox-exec -p
//!   <profile> <program>`.
//! - `Stdout` and `Stderr` are `Capture`, `Inherit`, `Null`, `Discard` or
//!   `Stream`. `Run::Await` executes those modes itself; `Spawn::Live` creates
//!   the same pipes and either exposes them through `Child::Take_Stdout` /
//!   `Take_Stderr` or drains untaken pipes in `Child::Wait` with the same
//!   capture, discard and stream rules.
//! - `Environment` entries are added to the inherited environment; setting
//!   `ClearEnvironment` starts from an empty environment instead.
//! - `Timeout` is one total deadline from before spawn to exit; `None` waits
//!   until exit or cancellation. `KillGrace` is how long Unix waits after
//!   `SIGTERM` before `SIGKILL` (zero kills immediately).
//! - `HideConsole` adds `CREATE_NO_WINDOW` on Windows; it has no effect
//!   elsewhere.
//! - `Ownership_Limits` carries the optional Windows job restrictions an owned
//!   `Spawn::Live` lease applies at attachment (`Ownership::Limits::Struct`:
//!   committed-memory caps, hard CPU rate, die-on-unhandled-exception); the
//!   default is empty and keeps the plain kill-on-close job. A non-empty value
//!   is required: when the lease cannot attach, `Spawn::Live` kills and reaps
//!   the child and returns `Error::Spawn`.
//!
//! ## Limits
//!
//! - The program is executed directly, never through a shell; arguments are
//!   passed verbatim. On macOS with `Sandbox_Profile` set the Hosted command
//!   builder invokes `/usr/bin/sandbox-exec` with the profile, program and
//!   arguments; setting a profile on a non-macOS target is a configuration
//!   error reported as `Error::Spawn` before any child starts.
//! - `Process_Group`, `Memory_Limit_Bytes` and `Parent_Death_Signal` are Unix
//!   policies; Windows ignores them (it uses `HideConsole` and the post-spawn
//!   Job Object owner, restricted by `Ownership_Limits`, instead); Unix ignores
//!   `Ownership_Limits`.
//! - `Run::Await` writes `Stdin::Bytes` once and closes it, or holds
//!   `Stdin::Piped` open without writing. `Spawn::Live` exposes a piped stdin
//!   to the caller for interactive duplex protocols; `Stdin::Bytes` is treated
//!   as a piped stdin there because the live caller owns the write end.

/// Default per-stream capture limit: 1 MiB.
pub const DEFAULT_OUTPUT_LIMIT: usize = 1024 * 1024;

/// Default grace between graceful and forced tree termination.
pub const DEFAULT_KILL_GRACE: Duration = Duration::from_millis(250);

/// One command and every bound the runner applies.
#[derive(Debug, Clone)]
pub struct Specification {
	/// Executable to run.
	pub Program: PathBuf,

	/// Arguments passed verbatim.
	pub Arguments: Vec<String>,

	/// Working directory; `None` inherits the parent's.
	pub WorkingDirectory: Option<PathBuf>,

	/// Extra environment entries added to the inherited environment.
	pub Environment: Vec<(String, String)>,

	/// Clear the inherited environment before applying `Environment`.
	pub ClearEnvironment: bool,

	/// Stdin handling.
	pub Stdin: Stdin,

	/// Stdout handling.
	pub Stdout: Output,

	/// Stderr handling.
	pub Stderr: Output,

	/// Total deadline from before spawn; `None` waits until exit or cancel.
	pub Timeout: Option<Duration>,

	/// Per-stream kept-byte limit for `Output::Capture`.
	pub OutputLimit: usize,

	/// Unix grace between `SIGTERM` and `SIGKILL`.
	pub KillGrace: Duration,

	/// Suppress a console window on Windows.
	pub HideConsole: bool,

	/// Start the child in its own Unix process group (`process_group(0)`).
	pub Process_Group: bool,

	/// Unix address-space limit in bytes applied through `RLIMIT_AS` before
	/// `exec`; `None` leaves the inherited limit.
	pub Memory_Limit_Bytes: Option<u64>,

	/// Send `SIGKILL` to the child when its parent dies
	/// (`PR_SET_PDEATHSIG`) on Linux/Android.
	pub Parent_Death_Signal: bool,

	/// macOS `sandbox-exec` SBPL profile text.
	pub Sandbox_Profile: Option<String>,

	/// Optional restrictions for the owned lease's Windows job object; empty
	/// keeps the plain kill-on-close job. A non-empty value makes the lease
	/// required (`Spawn::Live` kills and reaps the child and returns
	/// `Error::Spawn` when it cannot attach); Unix ignores it.
	pub Ownership_Limits: Ownership_Limits,
}

impl Specification {
	/// A specification for `Program` with the documented defaults.
	pub fn New(Program: impl Into<PathBuf>) -> Self {
		Self {
			Program: Program.into(),

			Arguments: Vec::new(),

			WorkingDirectory: None,

			Environment: Vec::new(),

			ClearEnvironment: false,

			Stdin: Stdin::Null,

			Stdout: Output::Capture,

			Stderr: Output::Capture,

			Timeout: None,

			OutputLimit: DEFAULT_OUTPUT_LIMIT,

			KillGrace: DEFAULT_KILL_GRACE,

			HideConsole: true,

			Process_Group: true,

			Memory_Limit_Bytes: None,

			Parent_Death_Signal: false,

			Sandbox_Profile: None,

			Ownership_Limits: Ownership_Limits::default(),
		}
	}

	/// Replaces the argument list.
	pub fn With_Arguments<I, S>(mut self, Arguments: I) -> Self
	where
		I: IntoIterator<Item = S>,
		S: Into<String>, {
		self.Arguments = Arguments.into_iter().map(Into::into).collect();

		self
	}

	/// Replaces the working directory.
	pub fn With_WorkingDirectory(
		mut self,

		Directory: impl Into<PathBuf>,
	) -> Self {
		self.WorkingDirectory = Some(Directory.into());

		self
	}

	/// Replaces the extra environment entries.
	pub fn With_Environment<I, K, V>(mut self, Environment: I) -> Self
	where
		I: IntoIterator<Item = (K, V)>,
		K: Into<String>,
		V: Into<String>, {
		self.Environment = Environment
			.into_iter()
			.map(|(Key, Value)| (Key.into(), Value.into()))
			.collect();

		self
	}

	/// Replaces the stdin mode.
	pub fn With_Stdin(mut self, Stdin: Stdin) -> Self {
		self.Stdin = Stdin;

		self
	}

	/// Replaces the stdout mode.
	pub fn With_Stdout(mut self, Stdout: Output) -> Self {
		self.Stdout = Stdout;

		self
	}

	/// Replaces the stderr mode.
	pub fn With_Stderr(mut self, Stderr: Output) -> Self {
		self.Stderr = Stderr;

		self
	}

	/// Sets one total deadline.
	pub fn With_Timeout(mut self, Timeout: Duration) -> Self {
		self.Timeout = Some(Timeout);

		self
	}

	/// Sets the per-stream capture limit.
	pub fn With_OutputLimit(mut self, OutputLimit: usize) -> Self {
		self.OutputLimit = OutputLimit;

		self
	}

	/// Replaces whether the child starts in its own Unix process group.
	pub fn With_Process_Group(mut self, Process_Group: bool) -> Self {
		self.Process_Group = Process_Group;

		self
	}

	/// Replaces the Unix address-space limit in bytes.
	pub fn With_Memory_Limit(mut self, Bytes: Option<u64>) -> Self {
		self.Memory_Limit_Bytes = Bytes;

		self
	}

	/// Replaces the Linux/Android parent-death signal policy.
	pub fn With_Parent_Death_Signal(
		mut self,

		Parent_Death_Signal: bool,
	) -> Self {
		self.Parent_Death_Signal = Parent_Death_Signal;

		self
	}

	/// Replaces the macOS `sandbox-exec` profile.
	pub fn With_Sandbox_Profile(mut self, Profile: Option<String>) -> Self {
		self.Sandbox_Profile = Profile;

		self
	}

	/// Replaces the optional owned-lease Windows job restrictions.
	pub fn With_Ownership_Limits(
		mut self,

		Ownership_Limits: Ownership_Limits,
	) -> Self {
		self.Ownership_Limits = Ownership_Limits;

		self
	}
}

use std::{path::PathBuf, time::Duration};

use super::{Output::Output, Stdin::Stdin};
use crate::Platform::Process::Ownership::Limits::Struct as Ownership_Limits;
