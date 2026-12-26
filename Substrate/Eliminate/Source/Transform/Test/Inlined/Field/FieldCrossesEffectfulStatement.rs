//! # Eliminate::Transform::Test::FieldCrossesEffectfulStatement: A field read crosses an effectful statement that does not touch its base.

#[test]
fn FieldCrossesEffectfulStatement() {

	AssertEliminates(
		"fn f() { let X = A.b; log(); g(X); }",

		"fn f() { log(); g(A.b); }",
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
