//! # Eliminate::Test::Syntactic::CastExprInlined: Assert a cast initialiser is unchanged.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let Code = raw_val() as i32; app_exit(Code); }",

		"fn f() { app_exit(raw_val() as i32); }",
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
