//! # Kernel::Shape: the arity shape of a value
//!
//! ## Contract
//!
//! - `KernelShapeEnum` is `Empty`, `One` or `Many(Count)`.
//! - `New::Fn(<Count>)` MUST map 0 to `Empty`, 1 to `One`, and every larger
//!   count to `Many(<Count>)`.
//! - `Count::Fn()` MUST return 0, 1 or the stored count.
//! - `IsEmpty::Fn()` MUST be true iff `Count()` is 0; `IsSingle::Fn()` MUST be
//!   true iff `Count()` is 1.
//! - `Add::Fn(<Other>)` MUST return the shape of the sum of both counts,
//!   saturating at `usize::MAX`.
//!
//! ## Limits
//!
//! - Arity only: no element types, no storage, no ordering.
//! - `Many(0)` and `Many(1)` are representable but `New` never produces them;
//!   callers compare through `Count`/`Is_Empty`/`Is_Single` instead.
//!
//! Schema index: this file holds `Shape::KernelShapeEnum` and declares its
//! children.

pub mod Add;

pub mod Count;

pub mod IsEmpty;

pub mod IsSingle;

pub mod New;

/// The arity shape of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelShapeEnum {
	Empty,

	One,

	Many(usize),
}
