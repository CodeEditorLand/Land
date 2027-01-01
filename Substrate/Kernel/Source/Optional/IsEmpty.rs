//! # Kernel::Optional::IsEmpty: whether the optional holds no value
//!
//! ## Contract
//!
//! - `Enum::Is_Empty(&self) -> bool`: true iff the optional holds no value.
//!
//! ## Limits
//!
//! - Reads the variant only.

impl<T> KernelOptional<T> {

	/// Whether the optional holds no value.
	pub fn Is_Empty(&self) -> bool { matches!(self, Self::Empty()) }
}

use super::KernelOptional;
