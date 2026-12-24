//! # Eliminate::Test::Syntactic::ClosureCaptureKept: (8) Both `F` and `X` are kept: `X` is captured by the closure and `F` is a
//!
//!     closure initialiser.

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",
		"fn f() { let X = heavy(); call(move || X); }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
