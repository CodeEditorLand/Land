//! # Kernel::Container::Take: consume the held value
//!
//! ## Contract
//!
//! - `Enum::Take(self) -> Option<T>`: consumes the container and returns its
//!   value when full.
//!
//! ## Limits
//!
//! - Consumes the container.

impl<T> Enum<T> {

	/// Consume the container and return its value.
	pub fn Take(self) -> Option<T> {
		match self {
			Self::Empty() => None,

			Self::Full(Value) => Some(Value),
		}
	}
}

use super::Enum;
