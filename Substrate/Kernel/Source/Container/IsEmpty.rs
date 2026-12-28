//! # Kernel::Container::IsEmpty: whether the container holds no value
//!
//! ## Contract
//!
//! - `Enum::Is_Empty(&self) -> bool`: true iff the container holds no value.
//!
//! ## Limits
//!
//! - Reads the variant only.

impl<T> Enum<T> {

	/// Whether the container holds no value.
	pub fn Is_Empty(&self) -> bool { matches!(self, Self::Empty()) }
}

use super::Enum;
