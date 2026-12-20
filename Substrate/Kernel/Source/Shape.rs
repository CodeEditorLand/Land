//! # Kernel::Shape: the arity shape of a value
//!
//! ## Contract
//!
//! - `Shape` is `Empty`, `One` or `Many(Count)`.
//! - `New(<Count>)` MUST map 0 to `Empty`, 1 to `One`, and every larger count
//!   to `Many(<Count>)`.
//! - `Count()` MUST return 0, 1 or the stored count.
//! - `Is_Empty()` MUST be true iff `Count()` is 0; `Is_Single()` MUST be true
//!   iff `Count()` is 1.
//! - `Add(<Other>)` MUST return the shape of the sum of both counts, saturating
//!   at `usize::MAX`.
//!
//! ## Limits
//!
//! - Arity only: no element types, no storage, no ordering.
//! - `Many(0)` and `Many(1)` are representable but `New` never produces them;
//!   callers compare through `Count`/`Is_Empty`/`Is_Single` instead.

/// The arity shape of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {

	Empty,

	One,

	Many(usize),
}

impl Shape {

	/// Build the shape for `Count`.
	pub fn New(Count:usize) -> Self {
		match Count {
			0 => Shape::Empty,

			1 => Shape::One,

			Other => Shape::Many(Other),
		}
	}

	/// How many items the shape describes.
	pub fn Count(self) -> usize {
		match self {
			Shape::Empty => 0,

			Shape::One => 1,

			Shape::Many(Count) => Count,
		}
	}

	/// Whether the shape is empty.
	pub fn Is_Empty(self) -> bool { self.Count() == 0 }

	/// Whether the shape is a single item.
	pub fn Is_Single(self) -> bool { self.Count() == 1 }

	/// The shape of the sum of both counts.
	pub fn Add(self, Other:Self) -> Self {
		Self::New(self.Count().saturating_add(Other.Count()))
	}
}
