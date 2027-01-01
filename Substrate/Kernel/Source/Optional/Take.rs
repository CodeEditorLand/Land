//! # Kernel::Optional::Take: consume the held value
//!
//! ## Contract
//!
//! - `Enum::Take(self) -> Option<T>`: consumes the optional and returns its
//!   value when full.
//!
//! ## Limits
//!
//! - Consumes the optional.

impl<T> KernelOptional<T> {

	/// Consume the optional and return its value.
	pub fn Take(self) -> Option<T> {
		match self {
			Self::Empty() => None,

			Self::Full(Value) => Some(Value),
		}
	}
}

use super::KernelOptional;
