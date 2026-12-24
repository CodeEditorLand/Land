//! # Kernel::Test::Support::Algebra::Count::ImplAlgebra: algebra implementation
//!
//! ## Contract
//!
//! - `Algebra<Shape, usize>::Fold` returns the shape's count.

use Kernel::{
	Algebra::Algebra,
	Shape::Enum as Shape,
};

use super::Struct;

impl Algebra<Shape, usize> for Struct {
	fn Fold(&self, Item:Shape) -> usize { Item.Count() }
}
