//! # Kernel::Optional::Map: map a full value
//!
//! ## Contract
//!
//! - `Enum::Map(<Change>) -> Enum<U>`: applies `Change` to a full value and
//!   keeps `Empty` empty.
//!
//! ## Limits
//!
//! - Runs `Change` only for a full value.

impl<T> KernelOptional<T> {
	/// Map a full value; keep an empty optional empty.
	pub fn Map<U>(self, Change: impl FnOnce(T) -> U) -> KernelOptional<U> {
		match self {
			Self::Empty() => KernelOptional::Empty(),

			Self::Full(Value) => KernelOptional::Full(Change(Value)),
		}
	}
}

use super::KernelOptional;
