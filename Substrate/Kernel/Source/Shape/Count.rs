//! # Kernel::Shape::Count: how many items the shape describes
//!
//! ## Contract
//!
//! - `Enum::Count(self) -> usize`: returns 0, 1 or the stored count.
//!
//! ## Limits
//!
//! - Arity only.

impl Enum {

	/// How many items the shape describes.
	pub fn Count(self) -> usize {
		match self {
			Enum::Empty => 0,

			Enum::One => 1,

			Enum::Many(Count) => Count,
		}
	}
}

use super::Enum;
