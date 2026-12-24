//! # Kernel::Group::FromSlice: build from a slice
//!
//! ## Contract
//!
//! - `Struct::From_Slice(<Item>) -> Struct`: builds a group by cloning a
//!   slice.
//!
//! ## Limits
//!
//! - Requires `T: Clone`; preserves order.

use super::Struct;

impl<T> Struct<T> {
	/// Build a group by cloning a slice.
	pub fn From_Slice(Item:&[T]) -> Self
	where
		T: Clone, {
		Self { Item:Item.to_vec() }
	}
}
