//! # Eliminate::Transform::Test::SimpleInline: A single-use literal binding is replaced at its read.

#[test]
fn SimpleInline() {
	AssertEliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
