//! # Kernel::Group::Iter: iterate items in order
//!
//! ## Contract
//!
//! - `Struct::Iter(&self) -> std::slice::Iter<'_, T>`: visits the items in
//!   insertion order.
//!
//! ## Limits
//!
//! - A slice iterator over the stored vector.

use super::Struct;

impl<T> Struct<T> {
	/// Visit the items in insertion order.
	pub fn Iter(&self) -> std::slice::Iter<'_, T> { self.Item.iter() }
}
