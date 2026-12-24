//! # Eliminate::Test::Syntactic::CastExprNeedsParen: Assert a cast initialiser used in a binary expression is unchanged.

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let X = val() as u16; let _ = X + 1; }",
		"fn f() { let _ = (val() as u16) + 1; }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
