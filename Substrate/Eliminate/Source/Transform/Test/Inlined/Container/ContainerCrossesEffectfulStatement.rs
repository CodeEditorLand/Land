//! # Eliminate::Transform::Test::ContainerCrossesEffectfulStatement: A literal container of field reads crosses an unrelated statement.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn ContainerCrossesEffectfulStatement() {
	AssertEliminates(
		"fn f() { let X = [A.b, C.d]; log(); g(X); }",
		"fn f() { log(); g([A.b, C.d]); }",
	);
}
