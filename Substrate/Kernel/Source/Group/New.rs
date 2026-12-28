//! # Kernel::Group::New: build from items
//!
//! ## Contract
//!
//! - `Struct::New(<Item>) -> Struct`: builds a group from its items.
//!
//! ## Limits
//!
//! - Preserves insertion order.

impl<T> Struct<T> {

	/// Build a group from its items.
	pub fn New(Item:Vec<T>) -> Self { Self { Item } }
}

use super::Struct;
