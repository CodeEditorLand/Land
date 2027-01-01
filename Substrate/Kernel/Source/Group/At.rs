//! # Kernel::Group::At: item at an index
//!
//! ## Contract
//!
//! - `Struct::At(<Index>) -> Option<&T>`: the item at `Index`, or `None` when
//!   out of range.
//!
//! ## Limits
//!
//! - Borrows; does not remove.

impl<T> KernelGroup<T> {

	/// The item at `Index`, or `None` when out of range.
	pub fn At(&self, Index:usize) -> Option<&T> { self.Item.get(Index) }
}

use super::KernelGroup;
