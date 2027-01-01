//! # Kernel::Group::Push: append one item
//!
//! ## Contract
//!
//! - `Struct::Push(<Item>)`: appends one item; `Count` increases by one.
//!
//! ## Limits
//!
//! - Appends at the end.

impl<T> KernelGroup<T> {
	/// Append one item.
	pub fn Push(&mut self, One: T) { self.Item.push(One); }
}

use super::KernelGroup;
