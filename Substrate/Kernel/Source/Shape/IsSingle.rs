//! # Kernel::Shape::IsSingle: whether the shape is a single item
//!
//! ## Contract
//!
//! - `Enum::Is_Single(self) -> bool`: true iff `Count()` is 1.
//!
//! ## Limits
//!
//! - Reads `Count` only.

impl KernelShapeEnum {

	/// Whether the shape is a single item.
	pub fn Is_Single(self) -> bool { self.Count() == 1 }
}

use super::KernelShapeEnum;
