//! # Reactor::Scratch::New: build an empty arena
//!
//! ## Contract
//!
//! - `new() -> Self` MUST build an arena with no allocations.
//!
//! ## Limits
//!
//! - Allocates a chunk lazily on first use.

impl super::Scratch {
	/// Build an empty scratch arena.
	pub fn new() -> Self { Self { arena: bumpalo::Bump::new(), used: 0 } }
}
