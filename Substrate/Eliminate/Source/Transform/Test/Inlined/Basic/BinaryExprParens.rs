//! # Eliminate::Transform::Test::BinaryExprParens: A binary initialiser in an operand position is parenthesised.

#[test]
fn BinaryExprParens() {

	AssertEliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",

		"fn f() { let _ = Y * (A + B); }",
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
