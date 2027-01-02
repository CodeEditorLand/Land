//! # Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Policy: declarative restart and backoff policy
//!
//! ## Contract
//!
//! - `Restart_Policy::Never`: a natural exit never schedules a restart; the
//!   supervisor settles `Stopped`.
//! - `Restart_Policy::Backoff { Initial, Maximum, Maximum_Attempts,
//!   Quiet_Window, Reset_On_Start }`: the restart delay doubles from `Initial`
//!   up to `Maximum` using `Hosted::Backoff::Exponential` indexed by the
//!   previous restart count (0-based: `Initial`, `2 * Initial`, ...). Up to
//!   `Maximum_Attempts` restarts are scheduled while the budget is below the
//!   ceiling; a quiet `Quiet_Window` since the last restart resets the budget
//!   to zero; `Reset_On_Start` also resets it after a successful spawn; a
//!   one-shot forced reload bypasses an exhausted budget once.
//! - `Restart_Decision::{Restart_After { Delay, Attempt }, Do_Not_Restart {
//!   Reason }}` is the pure result of one exit decision.
//! - `Restart_Refusal::{Policy_Never, Suppressed, Exhausted}` explains a
//!   refusal; `Restart_Begin::{Started, Suppressed, Running, In_Progress}` is
//!   the atomic answer to a restart worker asking to respawn.
//!
//! ## Limits
//!
//! - Pure policy values only: the supervisor state owns the budget counters,
//!   timers, suppression flags and the actual sleep; this module never sleeps.

/// How a supervised child is restarted after a natural exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart_Policy {
	/// Never restart.
	Never,

	/// Exponential backoff with a bounded crash-loop budget.
	Backoff {
		/// First delay.
		Initial: Duration,

		/// Ceiling for any delay.
		Maximum: Duration,

		/// Maximum restarts scheduled while the budget is below it.
		Maximum_Attempts: u32,

		/// Quiet time after the last restart that resets the budget.
		Quiet_Window: Duration,

		/// Reset the budget after a successful spawn as well.
		Reset_On_Start: bool,
	},
}

impl Default for Restart_Policy {
	fn default() -> Self { Self::Never }
}

/// Why a restart was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart_Refusal {
	/// The policy is `Never`.
	Policy_Never,

	/// The child is deliberately stopped; no respawn is scheduled.
	Suppressed,

	/// The crash-loop budget is exhausted.
	Exhausted,
}

/// The pure result of one exit or reload-restart decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart_Decision {
	/// Restart after `Delay`; `Attempt` is the 1-based restart budget count.
	Restart_After {
		/// Backoff delay to wait before the fresh spawn.
		Delay: Duration,

		/// Restart budget count after this decision.
		Attempt: u32,
	},

	/// Do not restart.
	Do_Not_Restart {
		/// Why the restart was refused.
		Reason: Restart_Refusal,
	},
}

/// Answer to a restart worker's atomic request to respawn a named child.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart_Begin {
	/// The caller now owns the respawn attempt; clear it with `End_Restart`.
	Started,

	/// Suppressed by a deliberate stop.
	Suppressed,

	/// A child is already starting, ready or stopping.
	Running,

	/// Another restart worker is already launching.
	In_Progress,
}

use std::time::Duration;
