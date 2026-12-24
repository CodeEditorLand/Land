//! # Eliminate::Transform::Test::ChainInline: A chain of bindings collapses to the final value in one run.

#[test]
fn ChainInline() {
	AssertEliminates(
		"fn f() { let A = 1; let B = A; g(B); }",
		"fn f() { g(1); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
