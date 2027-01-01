//! # Kernel::Group::Count: number of items
//!
//! ## Contract
//!
//! - `Struct::Count(&self) -> usize`: how many items the group holds.
//!
//! ## Limits
//!
//! - Reads the vector length only.

impl<T> KernelGroup<T> {

	/// How many items the group holds.
	pub fn Count(&self) -> usize { self.Item.len() }

	/// How many Containers the group holds (1 Container = 1 C).
	pub fn Container_Count(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.Item.len() as u64)
	}
}

use super::KernelGroup;
