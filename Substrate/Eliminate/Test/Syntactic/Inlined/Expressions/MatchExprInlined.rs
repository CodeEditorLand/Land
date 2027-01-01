//! # Eliminate::Test::Syntactic::MatchExprInlined: (14) A `match` initialiser is kept.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let R = match x { 1 => true, _ => false }; use_result(R); }",

		"fn f() { use_result(match x { 1 => true, _ => false }); }",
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
