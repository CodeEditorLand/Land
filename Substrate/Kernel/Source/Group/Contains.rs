//! # Kernel::Group::Contains: whether an equal item is present
//!
//! ## Contract
//!
//! - `Struct::Contains(<Item>) -> bool`: true iff an equal item is present (`T:
//!   PartialEq`).
//!
//! ## Limits
//!
//! - Linear scan; no hashing.

impl<T: PartialEq> KernelGroup<T> {
	/// Whether an equal item is present.
	pub fn Contains(&self, One: &T) -> bool { self.Item.contains(One) }
}

use super::KernelGroup;
