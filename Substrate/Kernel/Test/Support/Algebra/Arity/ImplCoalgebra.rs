//! # Kernel::Test::Support::Algebra::Arity::ImplCoalgebra: coalgebra implementation
//!
//! ## Contract
//!
//! - `Coalgebra<Shape, usize>::Unfold` returns the shape for the count.

impl Coalgebra<Shape, usize> for AlgebraArity {
	fn Unfold(&self, Value: usize) -> Shape { Shape::New(Value) }
}

use Kernel::{Coalgebra::Coalgebra, Shape::KernelShapeEnum as Shape};

use super::AlgebraArity;
