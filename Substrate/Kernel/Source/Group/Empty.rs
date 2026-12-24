//! # Kernel::Group::Empty: an empty group
//!
//! ## Contract
//!
//! - `Struct::Empty() -> Struct`: an empty group.
//!
//! ## Limits
//!
//! - Holds no items.

use super::Struct;

impl<T> Struct<T> {
	/// An empty group.
	pub fn Empty() -> Self { Self { Item:Vec::new() } }
}
