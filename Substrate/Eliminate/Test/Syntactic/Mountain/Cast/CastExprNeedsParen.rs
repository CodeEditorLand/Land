//! # Eliminate::Test::Syntactic::CastExprNeedsParen: Assert a cast initialiser used in a binary expression is unchanged.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let X = val() as u16; let _ = X + 1; }",

		"fn f() { let _ = (val() as u16) + 1; }",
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
