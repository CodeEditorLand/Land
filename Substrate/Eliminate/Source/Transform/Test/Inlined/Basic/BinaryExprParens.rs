//! # Eliminate::Transform::Test::BinaryExprParens: A binary initialiser in an operand position is parenthesised.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn BinaryExprParens() {
	AssertEliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",
		"fn f() { let _ = Y * (A + B); }",
	);
}
