//! # Kernel::Coalgebra: unfold a value into a shape
//!
//! ## Contract
//!
//! - `Coalgebra<Shape, Value>` exposes `Unfold(<Value>) -> <Shape>`.
//! - `Unfold` MUST be total over the value type the implementation accepts.
//! - Implementations MUST NOT mutate external state; an unfold is a pure
//!   mapping.
//!
//! ## Limits
//!
//! - One method only; no associated error, no coinductive equality, no
//!   allocation.
//! - The dual direction lives in `Algebra`.

/// An unfold from a value into a shape.
pub trait Coalgebra<Shape, Value> {

	/// Map one value to one shape.
	fn Unfold(&self, Value: Value) -> Shape;
}
