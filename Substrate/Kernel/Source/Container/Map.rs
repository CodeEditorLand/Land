//! # Kernel::Container::Map: map a full value
//!
//! ## Contract
//!
//! - `Enum::Map(<Change>) -> Enum<U>`: applies `Change` to a full value and
//!   keeps `Empty` empty.
//!
//! ## Limits
//!
//! - Runs `Change` only for a full value.

impl<T> Enum<T> {

	/// Map a full value; keep an empty container empty.
	pub fn Map<U>(self, Change:impl FnOnce(T) -> U) -> Enum<U> {
		match self {
			Self::Empty() => Enum::Empty(),

			Self::Full(Value) => Enum::Full(Change(Value)),
		}
	}
}

use super::Enum;
