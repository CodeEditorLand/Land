//! # Reactor::Supervisor::RestartPolicy: a bounded panic-restart budget
//!
//! ## Contract
//!
//! - `none()` MUST allow zero restarts (the default).
//! - `up_to(max_restarts)` MUST allow at most `max_restarts` restarts.
//! - `max_restarts() -> u32` MUST return the configured bound.
//!
//! ## Limits
//!
//! - Only panics count as failures; normal returns and cancellations never
//!   consume or trigger the budget.
//! - The bound is exact (`u32`), with no clamping; restart counting saturates
//!   at `u32::MAX` and can never exceed the configured bound.

/// A bounded budget of panic restarts for one supervised child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartPolicy {

	/// Maximum restarts allowed for the child.
	max_restarts:u32,
}

impl RestartPolicy {

	/// No restarts: the first panic is terminal.
	pub const fn none() -> Self { Self { max_restarts:0 } }

	/// Allow at most `max_restarts` restarts after panics.
	pub const fn up_to(max_restarts:u32) -> Self { Self { max_restarts } }

	/// Return the configured restart bound.
	pub const fn max_restarts(&self) -> u32 { self.max_restarts }
}

impl Default for RestartPolicy {

	fn default() -> Self { Self::none() }
}
