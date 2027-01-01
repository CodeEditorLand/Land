//! # Kernel::Test::Algebra::Coalgebra_Unfolds_Count_To_Shape: unfold a count
//!
//! ## Contract
//!
//! - `Unfold` maps 0 to `Shape::Empty`, 1 to `Shape::One` and `<N>` to
//!   `Shape::Many(<N>)`.

#[test]
fn Fn() {

	let F = Arity;

	assert_eq!(F.Unfold(0), Shape::Empty);

	assert_eq!(F.Unfold(1), Shape::One);

	assert_eq!(F.Unfold(3), Shape::Many(3));
}

use Kernel::{Coalgebra::Coalgebra, Shape::KernelShapeEnum as Shape};

use crate::Support::Algebra::Arity::AlgebraArity as Arity;
