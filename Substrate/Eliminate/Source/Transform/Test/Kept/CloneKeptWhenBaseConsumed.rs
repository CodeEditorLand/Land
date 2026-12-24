//! # Eliminate::Transform::Test::CloneKeptWhenBaseConsumed: A clone does not cross a consuming method call on its base.

#[test]
fn CloneKeptWhenBaseConsumed() {
	AssertUnchanged("fn f() { let X = A.clone(); let _ = A.unwrap(); g(X); }");
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
