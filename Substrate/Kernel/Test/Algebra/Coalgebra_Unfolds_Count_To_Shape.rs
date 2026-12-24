//! # Kernel::Test::Algebra::Coalgebra_Unfolds_Count_To_Shape: unfold a count
//!
//! ## Contract
//!
//! - `Unfold` maps 0 to `Shape::Empty`, 1 to `Shape::One` and `<N>` to
//!   `Shape::Many(<N>)`.

use Kernel::{
	Coalgebra::Coalgebra,
	Shape::Enum as Shape,
};

use crate::Support::Algebra::Arity::Struct as Arity;

#[test]
fn Fn() {
	let F = Arity;

	assert_eq!(F.Unfold(0), Shape::Empty);

	assert_eq!(F.Unfold(1), Shape::One);

	assert_eq!(F.Unfold(3), Shape::Many(3));
}
