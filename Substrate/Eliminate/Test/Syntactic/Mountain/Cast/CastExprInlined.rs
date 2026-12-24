//! # Eliminate::Test::Syntactic::CastExprInlined: Assert a cast initialiser is unchanged.

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let Code = raw_val() as i32; app_exit(Code); }",
		"fn f() { app_exit(raw_val() as i32); }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
