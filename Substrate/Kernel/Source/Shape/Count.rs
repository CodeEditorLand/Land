//! # Kernel::Shape::Count: how many items the shape describes
//!
//! ## Contract
//!
//! - `Enum::Count(self) -> usize`: returns 0, 1 or the stored count.
//!
//! ## Limits
//!
//! - Arity only.

impl KernelShapeEnum {

	/// How many items the shape describes.
	pub fn Count(self) -> usize {
		match self {
			KernelShapeEnum::Empty => 0,

			KernelShapeEnum::One => 1,

			KernelShapeEnum::Many(Count) => Count,
		}
	}

	/// How many Containers the shape describes (1 Container = 1 C).
	pub fn Container_Count(self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.Count() as u64)
	}
}

use super::KernelShapeEnum;
