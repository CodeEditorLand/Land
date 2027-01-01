//! # Kernel::Shape::Add: shape of the sum of two counts
//!
//! ## Contract
//!
//! - `Enum::Add(<Other>) -> Enum`: returns the shape of the sum of both counts,
//!   saturating at `usize::MAX`.
//!
//! ## Limits
//!
//! - Saturating addition only.

impl KernelShapeEnum {
	/// The shape of the sum of both counts.
	pub fn Add(self, Other: Self) -> Self {
		Self::New(self.Count().saturating_add(Other.Count()))
	}
}

use super::KernelShapeEnum;
