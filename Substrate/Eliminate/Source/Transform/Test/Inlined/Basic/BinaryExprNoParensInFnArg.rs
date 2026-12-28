//! # Eliminate::Transform::Test::BinaryExprNoParensInFnArg: A binary initialiser as a call argument needs no parentheses.

#[test]
fn BinaryExprNoParensInFnArg() {

	AssertEliminates(
		"fn f() { let X = A + B; foo(X); }",

		"fn f() { foo(A + B); }",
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
