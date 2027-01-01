//! # Kernel::Algebra: fold a shape into a value
//!
//! ## Contract
//!
//! - `Algebra<Shape, Value>` exposes `Fold(<Shape>) -> <Value>`.
//! - `Fold` MUST be total over the shape type the implementation accepts.
//! - Implementations MUST NOT mutate external state; a fold is a pure mapping.
//!
//! ## Limits
//!
//! - One method only; no associated error, no recursion budget, no allocation.
//! - The dual direction lives in `Coalgebra`.

/// A fold from a shape into a value.
pub trait Algebra<Shape, Value> {

	/// Map one shape to one value.
	fn Fold(&self, Shape: Shape) -> Value;
}
