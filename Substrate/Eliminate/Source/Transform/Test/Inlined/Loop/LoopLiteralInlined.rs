//! # Eliminate::Transform::Test::LoopLiteralInlined: A literal read inside a loop is still inlined.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn LoopLiteralInlined() {
	AssertEliminates(
		"fn f() { let X = 5; for item in &collection { process(item, X); } }",
		"fn f() { for item in &collection { process(item, 5); } }",
	);
}
