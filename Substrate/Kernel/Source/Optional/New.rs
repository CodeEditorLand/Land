//! # Kernel::Optional::New: build from an option
//!
//! ## Contract
//!
//! - `Enum::New(<Option>) -> Enum`: builds the matching state.
//!
//! ## Limits
//!
//! - `Some` becomes `Full`, `None` becomes `Empty`.

impl<T> KernelOptional<T> {

	/// Build from an optional value.
	pub fn New(Value:Option<T>) -> Self {
		match Value {
			Some(Value) => Self::Full(Value),

			None => Self::Empty(),
		}
	}
}

use super::KernelOptional;
