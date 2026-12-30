//! # Eliminate::Test::Syntactic::ChainInline: (2) Chained single-use bindings collapse over two passes.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let A = 1; let B = A; g(B); }",

		"fn f() { g(1); }",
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
