//! # Eliminate::Test::Syntactic::BinaryExprNoParensInFnArg: A binary initialiser in argument position is kept.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let X = A + B; foo(X); }",

		"fn f() { foo(A + B); }",
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
