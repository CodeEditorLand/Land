//! # Eliminate::Test::Syntactic::ChainInline: (2) Chained single-use bindings collapse over two passes.

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let A = 1; let B = A; g(B); }",
		"fn f() { g(1); }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
