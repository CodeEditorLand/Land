//! # Kernel::Test::Support::Algebra::Count::ImplAlgebra: algebra implementation
//!
//! ## Contract
//!
//! - `Algebra<Shape, usize>::Fold` returns the shape's count.

impl Algebra<Shape, usize> for AlgebraCount {

	fn Fold(&self, Item:Shape) -> usize { Item.Count() }
}

use Kernel::{Algebra::Algebra, Shape::KernelShapeEnum as Shape};

use super::AlgebraCount;
