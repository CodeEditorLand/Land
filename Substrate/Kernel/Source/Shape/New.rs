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

impl KernelShapeEnum {
	/// Build the shape for `Count`.
	pub fn New(Count: usize) -> Self {
		match Count {
			0 => KernelShapeEnum::Empty,

			1 => KernelShapeEnum::One,

			Other => KernelShapeEnum::Many(Other),
		}
	}

	/// Build the shape for a canonical Container count (1 Container = 1 C).
	pub fn From_Container_Count(Count: Carrier::ContainerCount) -> Self {
		Self::New(Count.Value() as usize)
	}
}

impl From<Carrier::ContainerCount> for KernelShapeEnum {
	fn from(Count: Carrier::ContainerCount) -> Self {
		Self::From_Container_Count(Count)
	}
}

impl From<KernelShapeEnum> for Carrier::ContainerCount {
	fn from(Shape: KernelShapeEnum) -> Self { Shape.Container_Count() }
}

use super::KernelShapeEnum;
