//! # Eliminate::Transform::Test::LoopFieldUnusedBaseInlined: A field read whose base is never used after the declaration may move into
//!
//! a loop.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn LoopFieldUnusedBaseInlined() {
	AssertEliminates(
		"fn f() { let X = A.b; for item in &collection { process(item, X); } }",
		"fn f() { for item in &collection { process(item, A.b); } }",
	);
}
