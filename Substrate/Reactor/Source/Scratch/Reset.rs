//! # Reactor::Scratch::Reset: reclaim every allocation
//!
//! ## Contract
//!
//! - `reset()` MUST reclaim every allocation and leave the arena empty.
//!
//! ## Limits
//!
//! - Any outstanding borrows must end before `reset` can be called.

impl super::Scratch {

	/// Reclaim every allocation.
	pub fn reset(&mut self) {
		self.arena.reset();

		self.used = 0;
	}
}
