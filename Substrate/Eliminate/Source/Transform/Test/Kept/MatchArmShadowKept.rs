//! # Eliminate::Transform::Test::MatchArmShadowKept: A `match` arm pattern binding the name shadows the outer binding in the arm body.

#[test]
fn MatchArmShadowKept() {

	AssertUnchanged(
		"fn f() { let X = 5; match opt() { Some(X) => g(X), None => {} } }",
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
