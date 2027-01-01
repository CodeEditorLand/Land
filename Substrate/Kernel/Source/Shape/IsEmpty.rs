//! # Kernel::Shape::IsEmpty: whether the shape is empty
//!
//! ## Contract
//!
//! - `Enum::Is_Empty(self) -> bool`: true iff `Count()` is 0.
//!
//! ## Limits
//!
//! - Reads `Count` only.

impl KernelShapeEnum {

	/// Whether the shape is empty.
	pub fn Is_Empty(self) -> bool { self.Count() == 0 }
}

use super::KernelShapeEnum;
