//! # Eliminate::Transform::Test::DestructuredShadowKept: A destructured inner binding shadows the outer one; the outer value is not spliced into the inner read.

#[test]
fn DestructuredShadowKept() {

	AssertUnchanged(
		"fn f() { let X = 5; { let (X, Y) = pair(); g(X); h(Y); } }",
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
