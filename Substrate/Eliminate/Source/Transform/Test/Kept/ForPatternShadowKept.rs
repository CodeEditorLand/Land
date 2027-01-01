//! # Eliminate::Transform::Test::ForPatternShadowKept: A `for` pattern binding the name shadows the outer binding in the loop body.

#[test]
fn ForPatternShadowKept() {

	AssertUnchanged("fn f() { let X = 5; for X in items() { g(X); } }");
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
