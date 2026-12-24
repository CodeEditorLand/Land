//! # Eliminate::Transform::Test::FieldKeptWhenBaseMutated: A field read does not cross a write to its base.

#[test]
fn FieldKeptWhenBaseMutated() {
	AssertUnchanged("fn f() { let X = A.b; A.b = 2; g(X); }");
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
