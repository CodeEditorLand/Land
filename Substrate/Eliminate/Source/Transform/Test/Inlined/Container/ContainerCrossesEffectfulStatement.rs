//! # Eliminate::Transform::Test::ContainerCrossesEffectfulStatement: A literal container of field reads crosses an unrelated statement.

#[test]
fn ContainerCrossesEffectfulStatement() {

	AssertEliminates(
		"fn f() { let X = [A.b, C.d]; log(); g(X); }",

		"fn f() { log(); g([A.b, C.d]); }",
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
