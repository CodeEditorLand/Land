//! # Eliminate::Transform::Test::FieldCrossesPureMethodStatement: A field read crosses an intervening pure method call on its base.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn FieldCrossesPureMethodStatement() {
	AssertEliminates(
		"fn f() { let X = A.b; let n = A.len(); g(X); }",
		"fn f() { let n = A.len(); g(A.b); }",
	);
}
