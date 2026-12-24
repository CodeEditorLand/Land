//! # Kernel::Test::Support::Algebra::Count::ImplAlgebra: algebra implementation
//!
//! ## Contract
//!
//! - `Algebra<Shape, usize>::Fold` returns the shape's count.

impl Algebra<Shape, usize> for Struct {
	fn Fold(&self, Item:Shape) -> usize { Item.Count() }
}

use Kernel::{
	Algebra::Algebra,
	Shape::Enum as Shape,
};

use super::Struct;
