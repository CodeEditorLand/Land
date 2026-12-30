//! # Kernel::Group::Count: number of items
//!
//! ## Contract
//!
//! - `Struct::Count(&self) -> usize`: how many items the group holds.
//!
//! ## Limits
//!
//! - Reads the vector length only.

impl<T> Struct<T> {

	/// How many items the group holds.
	pub fn Count(&self) -> usize { self.Item.len() }
}

use super::Struct;
