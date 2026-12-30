//! # Hosted::Process::Specification: one command and every bound the runner applies
//!
//! ## Contract
//!
//! - `New(Program)` starts from the safe defaults: no arguments, inherited
//!   working directory and environment, null stdin, captured stdout/stderr, no
//!   deadline, a 1 MiB per-stream capture limit, a 250 ms kill grace and a
//!   hidden console on Windows. `Stdin` may be set to `Null`, `Inherit`,
//!   `Bytes` (written to a piped stdin and then closed) or `Piped` (piped and
//!   kept open, nothing written).
//! - `With_Arguments`, `With_WorkingDirectory`, `With_Environment`,
//!   `With_Stdin`, `With_Stdout`, `With_Stderr`, `With_Timeout` and
//!   `With_OutputLimit` return the specification with that field replaced.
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
//!
//! ## Limits
//!
//! - The program is executed directly, never through a shell; arguments are
//!   passed verbatim.
//! - `Run::Await` writes `Stdin::Bytes` once and closes it, or holds
//!   `Stdin::Piped` open without writing. `Spawn::Live` exposes a piped stdin
//!   to the caller for interactive duplex protocols; `Stdin::Bytes` is treated
//!   as a piped stdin there because the live caller owns the write end.

/// Default per-stream capture limit: 1 MiB.
pub const DEFAULT_OUTPUT_LIMIT:usize = 1024 * 1024;

/// Default grace between graceful and forced tree termination.
pub const DEFAULT_KILL_GRACE:Duration = Duration::from_millis(250);

/// One command and every bound the runner applies.
#[derive(Debug, Clone)]
pub struct Specification {

	/// Executable to run.
	pub Program:PathBuf,

	/// Arguments passed verbatim.
	pub Arguments:Vec<String>,

	/// Working directory; `None` inherits the parent's.
	pub WorkingDirectory:Option<PathBuf>,

	/// Extra environment entries added to the inherited environment.
	pub Environment:Vec<(String, String)>,

	/// Clear the inherited environment before applying `Environment`.
	pub ClearEnvironment:bool,

	/// Stdin handling.
	pub Stdin:Stdin,

	/// Stdout handling.
	pub Stdout:Output,

	/// Stderr handling.
	pub Stderr:Output,

	/// Total deadline from before spawn; `None` waits until exit or cancel.
	pub Timeout:Option<Duration>,

	/// Per-stream kept-byte limit for `Output::Capture`.
	pub OutputLimit:usize,

	/// Unix grace between `SIGTERM` and `SIGKILL`.
	pub KillGrace:Duration,

	/// Suppress a console window on Windows.
	pub HideConsole:bool,
}

impl Specification {

	/// A specification for `Program` with the documented defaults.
	pub fn New(Program:impl Into<PathBuf>) -> Self {
		Self {
			Program:Program.into(),

			Arguments:Vec::new(),

			WorkingDirectory:None,

			Environment:Vec::new(),

			ClearEnvironment:false,

			Stdin:Stdin::Null,

			Stdout:Output::Capture,

			Stderr:Output::Capture,

			Timeout:None,

			OutputLimit:DEFAULT_OUTPUT_LIMIT,

			KillGrace:DEFAULT_KILL_GRACE,

			HideConsole:true,
		}
	}

	/// Replaces the argument list.
	pub fn With_Arguments<I, S>(mut self, Arguments:I) -> Self
	where
		I: IntoIterator<Item = S>,

		S: Into<String>, {
		self.Arguments = Arguments.into_iter().map(Into::into).collect();

		self
	}

	/// Replaces the working directory.
	pub fn With_WorkingDirectory(
		mut self,

		Directory:impl Into<PathBuf>,
	) -> Self {
		self.WorkingDirectory = Some(Directory.into());

		self
	}

	/// Replaces the extra environment entries.
	pub fn With_Environment<I, K, V>(mut self, Environment:I) -> Self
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
	pub fn With_Stdin(mut self, Stdin:Stdin) -> Self {
		self.Stdin = Stdin;

		self
	}

	/// Replaces the stdout mode.
	pub fn With_Stdout(mut self, Stdout:Output) -> Self {
		self.Stdout = Stdout;

		self
	}

	/// Replaces the stderr mode.
	pub fn With_Stderr(mut self, Stderr:Output) -> Self {
		self.Stderr = Stderr;

		self
	}

	/// Sets one total deadline.
	pub fn With_Timeout(mut self, Timeout:Duration) -> Self {
		self.Timeout = Some(Timeout);

		self
	}

	/// Sets the per-stream capture limit.
	pub fn With_OutputLimit(mut self, OutputLimit:usize) -> Self {
		self.OutputLimit = OutputLimit;

		self
	}
}

use std::{path::PathBuf, time::Duration};

use super::{Output, Stdin};
