//! # Eliminate::Transform::Test::IfLetShadowKept: An `if let` pattern binding the name shadows the outer binding in the then-branch.

#[test]
fn IfLetShadowKept() {

	AssertUnchanged("fn f() { let X = 5; if let Some(X) = opt() { g(X); } }");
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
