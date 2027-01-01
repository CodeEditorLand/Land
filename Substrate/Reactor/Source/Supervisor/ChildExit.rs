//! # Reactor::Supervisor::ChildExit: a terminal child report
//!
//! ## Contract
//!
//! - `child` MUST be the supervisor-local id returned when the child was
//!   spawned.
//! - `outcome` MUST describe how the child ended.
//! - `restarts` MUST be the number of restarts already spent on this child
//!   before the terminal exit.
//!
//! ## Limits
//!
//! - One exit is produced per child at its terminal end; intermediate panics
//!   that were restarted are counted in `restarts` but do not produce exits.

/// A terminal exit reported by `Supervisor::join_next` or `wait_all`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildExit<T> {
	/// The supervisor-local id of the child that ended.
	pub child: super::ChildID,

	/// How the child ended.
	pub outcome: super::ChildOutcome<T>,

	/// Restarts spent on this child before this terminal exit.
	pub restarts: u32,
}
