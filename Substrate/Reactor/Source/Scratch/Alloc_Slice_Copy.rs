//! # Reactor::Scratch::Alloc_Slice_Copy: copy a slice into the arena
//!
//! ## Contract
//!
//! - `alloc_slice_copy(source) -> &mut [T]` MUST copy `source` into the arena
//!   and return a mutable borrow valid until `reset` or drop.
//!
//! ## Limits
//!
//! - The returned borrow keeps the arena mutably borrowed.

impl super::Scratch {
	/// Copy `source` into the arena and return it.
	pub fn alloc_slice_copy<T: Copy>(&mut self, source: &[T]) -> &mut [T] {
		let length = source.len().saturating_mul(std::mem::size_of::<T>());

		let allocated = self.arena.alloc_slice_copy(source);

		self.used = self.used.saturating_add(length);

		allocated
	}
}
