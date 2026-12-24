//! # Kernel::Container::Get: borrow the held value
//!
//! ## Contract
//!
//! - `Enum::Get(&self) -> Option<&T>`: returns `Some(&Value)` when full, else
//!   `None`.
//!
//! ## Limits
//!
//! - Borrows; does not consume.

use super::Enum;

impl<T> Enum<T> {
	/// Borrow the held value.
	pub fn Get(&self) -> Option<&T> {
		match self {
			Self::Empty() => None,

			Self::Full(Value) => Some(Value),
		}
	}
}
