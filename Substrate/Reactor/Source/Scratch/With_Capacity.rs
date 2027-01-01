//! # Reactor::Scratch::With_Capacity: build an empty arena with reserved space
//!
//! ## Contract
//!
//! - `with_capacity(bytes) -> Self` MUST build an arena with room for at least
//!   `bytes` before growing.
//!
//! ## Limits
//!
//! - The reservation is a starting chunk size, not a hard cap.

impl super::Scratch {
	/// Build an empty scratch arena with reserved space.
	pub fn with_capacity(bytes: usize) -> Self {
		Self { arena: bumpalo::Bump::with_capacity(bytes), used: 0 }
	}
}
