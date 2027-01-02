//! # Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event: typed correlated lifecycle and log events
//!
//! ## Contract
//!
//! - `Event_Sink`: synchronous, thread-safe callback receiving every
//!   `Supervisor_Event` of the child it was installed with. It is invoked from
//!   the supervisor's tasks; sinks must not block and must not call back into a
//!   blocking supervisor operation.
//! - `Supervisor_Event::Spawned { Name, PID, Generation, Correlation,
//!   Lease_Attached }`: the child spawned; the owned lease was attached to the
//!   named registry before any IO is forwarded (`Lease_Attached` is false when
//!   attachment failed and the tree fallback remains).
//! - `Lease_Failed { Name, PID, Message }`: the owned lease could not be
//!   attached; the child keeps running with the snapshot-walk fallback.
//! - `Ready { Name, PID, Generation }`: readiness is satisfied (`Immediate`
//!   emits it right after `Spawned`).
//! - `Readiness_Failed { Name, PID, Generation, Timeout, Last_Error }`: the
//!   probe budget expired; the supervisor terminates the child and settles
//!   `Failed`.
//! - `Log(Log_Record)`: one correlated stdout/stderr line.
//! - `Exited { Name, PID, Generation, Status, ExitCode, Success, Elapsed }`:
//!   the child ended on its own (not through a supervisor stop request). This
//!   is emitted before any `Restart_Scheduled` / `Restart_Refused` event and
//!   before the snapshot leaves the running phase, so a sink records the exit
//!   facts before pollers observe the child as gone.
//! - `Restart_Scheduled { Name, Attempt, Delay }`: the policy scheduled a fresh
//!   spawn after `Delay`; `Attempt` is the restart budget count and the delay
//!   is delivered to the per-name respawn worker installed by `With_Respawn`.
//! - `Restart_Refused { Name, Reason }`: the policy refused a restart.
//! - `Stopped { Name, PID, Generation }`: a stop request or readiness failure
//!   settled the child; `PID` is the last known direct child PID.
//! - `Failed { Name, PID, Generation, Message }`: the runner failed after spawn
//!   (wait failure) or before reporting a spawn (the caller receives
//!   `Start_Error` instead).
//! - `Respawn_Started { Name, Delay }`: the worker woke after `Delay`, passed
//!   `Begin_Restart`, and is about to run the product `Respawn` closure.
//! - `Respawn_Settled { Name, Success, Message }`: the rebuild finished and
//!   `End_Restart` already reset (success) or preserved (failure) the restart
//!   budget; `Message` is empty on success.
//! - `Respawn_Skipped { Name, Reason }`: `Begin_Restart` refused a due
//!   respawn with `Respawn_Skip::Suppressed`, `Running` or `In_Progress`.
//!
//! ## Limits
//!
//! - Events are in-process only; there is no persistence or replay.
//! - Ordering between the two log streams is by emission sequence, not by pipe
//!   write order; each stream's own lines stay ordered.

/// Synchronous sink for correlated supervisor events and log lines.
pub type Event_Sink = Arc<dyn Fn(Supervisor_Event) + Send + Sync>;

/// One typed event emitted by a supervised child.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Supervisor_Event {
	/// The child spawned and its lease was attached (or failed).
	Spawned {
		/// Stable child identity.
		Name: String,

		/// Direct child PID.
		PID: u32,

		/// Monotonic spawn generation.
		Generation: u32,

		/// Correlation key `<Name>#g<Generation>`.
		Correlation: String,

		/// Whether the owned lease was attached to the named registry.
		Lease_Attached: bool,
	},

	/// The owned lease could not be attached to the child.
	Lease_Failed {
		/// Stable child identity.
		Name: String,

		/// Direct child PID.
		PID: u32,

		/// Why attachment failed.
		Message: String,
	},

	/// The readiness probe is satisfied.
	Ready {
		/// Stable child identity.
		Name: String,

		/// Direct child PID.
		PID: u32,

		/// Monotonic spawn generation.
		Generation: u32,
	},

	/// The readiness budget expired and the child is being terminated.
	Readiness_Failed {
		/// Stable child identity.
		Name: String,

		/// Direct child PID.
		PID: u32,

		/// Monotonic spawn generation.
		Generation: u32,

		/// Configured readiness budget.
		Timeout: Duration,

		/// Last observed probe failure.
		Last_Error: String,
	},

	/// One correlated log line.
	Log(Log_Record),

	/// The child ended on its own.
	Exited {
		/// Stable child identity.
		Name: String,

		/// Direct child PID.
		PID: u32,

		/// Monotonic spawn generation.
		Generation: u32,

		/// How the runner settled.
		Status: crate::Process::Status::Status,

		/// Real exit code when one exists.
		ExitCode: Option<i32>,

		/// Whether the child exited normally with code 0.
		Success: bool,

		/// Wall time from before spawn until settlement and reader drain.
		Elapsed: Duration,
	},

	/// A restart was scheduled after the given delay.
	Restart_Scheduled {
		/// Stable child identity.
		Name: String,

		/// Restart budget count after this decision.
		Attempt: u32,

		/// Backoff delay before the fresh spawn.
		Delay: Duration,
	},

	/// A restart was refused by policy or suppression.
	Restart_Refused {
		/// Stable child identity.
		Name: String,

		/// Why the restart was refused.
		Reason: super::Restart_Policy::Restart_Refusal,
	},

	/// The child settled after a stop request or readiness failure.
	Stopped {
		/// Stable child identity.
		Name: String,

		/// Last known direct child PID.
		PID: Option<u32>,

		/// Monotonic spawn generation.
		Generation: u32,
	},

	/// The runner failed after spawn or before reporting a spawn.
	Failed {
		/// Stable child identity.
		Name: String,

		/// Last known direct child PID.
		PID: Option<u32>,

		/// Monotonic spawn generation.
		Generation: u32,

		/// Failure text.
		Message: String,
	},

	/// The respawn worker began rebuilding after its backoff delay.
	Respawn_Started {
		/// Stable child identity.
		Name: String,

		/// Backoff delay that elapsed before the rebuild.
		Delay: Duration,
	},

	/// The respawn worker finished its rebuild attempt.
	Respawn_Settled {
		/// Stable child identity.
		Name: String,

		/// Whether the rebuilt launch succeeded.
		Success: bool,

		/// Failure text when the rebuild failed, otherwise empty.
		Message: String,
	},

	/// A scheduled respawn was skipped before rebuilding.
	Respawn_Skipped {
		/// Stable child identity.
		Name: String,

		/// Why the respawn was skipped.
		Reason: Respawn_Skip,
	},
}

use std::{sync::Arc, time::Duration};

use super::{Log_Record::Log_Record, Respawn::Respawn_Skip};
