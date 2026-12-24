//! # Eliminate::Transform::Test::BinaryExprNoParensInFnArg: A binary initialiser as a call argument needs no parentheses.

#[test]
fn BinaryExprNoParensInFnArg() {
	AssertEliminates(
		"fn f() { let X = A + B; foo(X); }",
		"fn f() { foo(A + B); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
