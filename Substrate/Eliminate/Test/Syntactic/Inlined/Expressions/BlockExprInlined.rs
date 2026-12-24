//! # Eliminate::Test::Syntactic::BlockExprInlined: (15) A block initialiser is kept.

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let V = { compute() }; g(V); }",
		"fn f() { g({ compute() }); }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
