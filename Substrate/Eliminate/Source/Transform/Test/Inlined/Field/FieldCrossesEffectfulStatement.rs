//! # Eliminate::Transform::Test::FieldCrossesEffectfulStatement: A field read crosses an effectful statement that does not touch its base.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn FieldCrossesEffectfulStatement() {
	AssertEliminates(
		"fn f() { let X = A.b; log(); g(X); }",
		"fn f() { log(); g(A.b); }",
	);
}
