//! # Eliminate::Test::Syntactic::ShadowFirstThenInline: (7) Shadow: first binding used once before the shadow; second used once
//!
//!     after.  Both should be inlined independently.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let X = 1; f(X); let X = 2; g(X); }",
		"fn f() { f(1); g(2); }",
	);
}
