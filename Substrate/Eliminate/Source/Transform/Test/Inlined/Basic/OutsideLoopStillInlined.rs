//! # Eliminate::Transform::Test::OutsideLoopStillInlined: A literal binding read outside any loop is still inlined.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn OutsideLoopStillInlined() {
	AssertEliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
}
