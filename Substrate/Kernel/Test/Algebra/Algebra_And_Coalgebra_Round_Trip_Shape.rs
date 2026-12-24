//! # Kernel::Test::Algebra::Algebra_And_Coalgebra_Round_Trip_Shape: round-trip
//!
//! ## Contract
//!
//! - `Fold(Unfold(<N>))` equals `<N>` for `N` in `0..5`.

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

	for Counted in 0..5 {
		assert_eq!(A.Fold(Arity.Unfold(Counted)), Counted);
	}
}
