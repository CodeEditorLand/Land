//! # Kernel::Test::Support::Algebra::Arity::ImplCoalgebra: coalgebra implementation
//!
//! ## Contract
//!
//! - `Coalgebra<Shape, usize>::Unfold` returns the shape for the count.

impl Coalgebra<Shape, usize> for Struct {
	fn Unfold(&self, Value:usize) -> Shape { Shape::New(Value) }
}

use Kernel::{
	Coalgebra::Coalgebra,
	Shape::Enum as Shape,
};

use super::Struct;
