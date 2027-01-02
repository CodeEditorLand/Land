//! # Hosted::Debounce::Arm::Arm: one timer arming request from the coalescer
//!
//! ## Contract
//!
//! - `Delay`: how long from the `Now` passed to `Arm_After` until the earliest
//!   pending entry becomes ready.
//! - `Generation`: the generation the timer must send back in `Tick`.
//!
//! ## Limits
//!
//! - A plain value: the owner passes it to `Timer::Arm` and nothing else.

use std::time::Duration;

/// Delay and generation an owner hands to its timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arm {
	/// Remaining time until the earliest pending deadline.
	pub Delay: Duration,

	/// Generation the firing tick must carry.
	pub Generation: u64,
}
