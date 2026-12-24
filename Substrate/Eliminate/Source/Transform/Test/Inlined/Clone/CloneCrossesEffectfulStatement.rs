//! # Eliminate::Transform::Test::CloneCrossesEffectfulStatement: A clone crosses an effectful statement that does not touch its base.

#[test]
fn CloneCrossesEffectfulStatement() {
	AssertEliminates(
		"fn f() { let X = A.clone(); log(); g(X); }",
		"fn f() { log(); g(A.clone()); }",
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
