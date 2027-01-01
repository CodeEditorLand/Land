//! # Reactor::Scratch::Alloc_Str: copy a string into the arena
//!
//! ## Contract
//!
//! - `alloc_str(source) -> &str` MUST copy `source` into the arena and return a
//!   borrow valid until `reset` or drop.
//!
//! ## Limits
//!
//! - The returned borrow keeps the arena mutably borrowed.

impl super::Scratch {
	/// Copy `source` into the arena and return it.
	pub fn alloc_str(&mut self, source: &str) -> &str {
		let length = source.len();

		let allocated = self.arena.alloc_str(source);

		self.used = self.used.saturating_add(length);

		&*allocated
	}
}
