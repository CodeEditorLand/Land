//! # Kernel::Shape::New: build the shape for a count
//!
//! ## Contract
//!
//! - `Enum::New(<Count>) -> Enum`: maps 0 to `Empty`, 1 to `One`, and every
//!   larger count to `Many(<Count>)`.
//!
//! ## Limits
//!
//! - Never produces `Many(0)` or `Many(1)`.

impl Enum {

	/// Build the shape for `Count`.
	pub fn New(Count:usize) -> Self {
		match Count {
			0 => Enum::Empty,

			1 => Enum::One,

			Other => Enum::Many(Other),
		}
	}
}

use super::Enum;
