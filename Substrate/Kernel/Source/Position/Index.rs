//! # Kernel::Position::Index: stored index
//!
//! ## Contract
//!
//! - `Struct::Index(self) -> usize`: the stored zero-based index.
//!
//! ## Limits
//!
//! - Reads the stored field only.

impl KernelPosition {
	/// The stored zero-based index.
	pub fn Index(self) -> usize { self.0 }

	/// The stored zero-based index as a canonical Container count (1 Container
	/// = 1 C).
	pub fn Container_Count(self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.0 as u64)
	}
}

use super::KernelPosition;
