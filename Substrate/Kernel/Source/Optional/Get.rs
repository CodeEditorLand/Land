//! # Kernel::Optional::Get: borrow the held value
//!
//! ## Contract
//!
//! - `Enum::Get(&self) -> Option<&T>`: returns `Some(&Value)` when full, else
//!   `None`.
//!
//! ## Limits
//!
//! - Borrows; does not consume.

impl<T> KernelOptional<T> {

	/// Borrow the held value.
	pub fn Get(&self) -> Option<&T> {
		match self {
			Self::Empty() => None,

			Self::Full(Value) => Some(Value),
		}
	}
}

use super::KernelOptional;
