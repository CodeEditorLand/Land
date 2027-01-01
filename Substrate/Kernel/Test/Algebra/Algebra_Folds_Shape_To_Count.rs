//! # Kernel::Test::Algebra::Algebra_Folds_Shape_To_Count: fold a shape
//!
//! ## Contract
//!
//! - `Fold` maps `Shape::Empty` to 0, `Shape::One` to 1 and `Shape::Many(<N>)`
//!   to `<N>`.

#[test]
fn Fn() {

	let F = Count;

	assert_eq!(F.Fold(Shape::Empty), 0);

	assert_eq!(F.Fold(Shape::One), 1);

	assert_eq!(F.Fold(Shape::Many(4)), 4);
}

use Kernel::{Algebra::Algebra, Shape::KernelShapeEnum as Shape};

use crate::Support::Algebra::Count::AlgebraCount as Count;
