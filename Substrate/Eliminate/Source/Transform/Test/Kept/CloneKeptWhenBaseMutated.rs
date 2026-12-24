//! # Eliminate::Transform::Test::CloneKeptWhenBaseMutated: A clone does not cross a mutating method call on its base.

#[test]
fn CloneKeptWhenBaseMutated() {
	AssertUnchanged("fn f() { let X = A.clone(); A.push(1); g(X); }");
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
