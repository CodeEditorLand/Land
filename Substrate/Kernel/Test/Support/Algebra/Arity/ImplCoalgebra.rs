//! # Kernel::Test::Support::Algebra::Arity::ImplCoalgebra: coalgebra implementation
//!
//! ## Contract
//!
//! - `Coalgebra<Shape, usize>::Unfold` returns the shape for the count.

use Kernel::{
	Coalgebra::Coalgebra,
	Shape::Enum as Shape,
};

use super::Struct;

impl Coalgebra<Shape, usize> for Struct {
	fn Unfold(&self, Value:usize) -> Shape { Shape::New(Value) }
}
