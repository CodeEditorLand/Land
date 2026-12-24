//! # Kernel::Test::Algebra::Algebra_And_Coalgebra_Are_Pure: purity
//!
//! ## Contract
//!
//! - Repeated `Fold`/`Unfold` calls on the same input return the same value.

use Kernel::{
	Algebra::Algebra,
	Coalgebra::Coalgebra,
};

use crate::Support::Algebra::{
	Arity::Struct as Arity,
	Count::Struct as Count,
};

#[test]
fn Fn() {
	let A = Count;

	let C = Arity;

	assert_eq!(A.Fold(C.Unfold(2)), 2);

	assert_eq!(A.Fold(C.Unfold(2)), 2);
}
