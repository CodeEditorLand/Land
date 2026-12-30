//! # Eliminate::Test::Syntactic::BlockExprInlined: (15) A block initialiser is kept.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let V = { compute() }; g(V); }",

		"fn f() { g({ compute() }); }",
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
