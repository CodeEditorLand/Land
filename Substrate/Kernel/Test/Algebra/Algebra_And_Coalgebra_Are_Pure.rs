//! # Kernel::Test::Algebra::Algebra_And_Coalgebra_Are_Pure: purity
//!
//! ## Contract
//!
//! - Repeated `Fold`/`Unfold` calls on the same input return the same value.

#[test]
fn Fn() {
	let A = Count;

	let C = Arity;

	assert_eq!(A.Fold(C.Unfold(2)), 2);

	assert_eq!(A.Fold(C.Unfold(2)), 2);
}

use Kernel::{Algebra::Algebra, Coalgebra::Coalgebra};

use crate::Support::Algebra::{
	Arity::AlgebraArity as Arity,
	Count::AlgebraCount as Count,
};
