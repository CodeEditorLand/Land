//! # Kernel::Group::IsEmpty: whether the group holds no items
//!
//! ## Contract
//!
//! - `Struct::Is_Empty(&self) -> bool`: whether the group holds no items.
//!
//! ## Limits
//!
//! - True iff `Count` is zero.

impl<T> KernelGroup<T> {

	/// Whether the group holds no items.
	pub fn Is_Empty(&self) -> bool { self.Item.is_empty() }
}

use super::KernelGroup;
