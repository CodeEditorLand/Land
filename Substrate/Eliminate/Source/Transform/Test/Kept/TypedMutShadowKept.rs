//! # Eliminate::Transform::Test::TypedMutShadowKept: A typed `mut` inner binding shadows the outer one; the outer value is not spliced into the inner read.

#[test]
fn TypedMutShadowKept() {

	AssertUnchanged("fn f() { let X = 5; { let mut X: i32 = 2; g(X); } }");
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
