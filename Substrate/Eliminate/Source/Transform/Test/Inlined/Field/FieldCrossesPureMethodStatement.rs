//! # Eliminate::Transform::Test::FieldCrossesPureMethodStatement: A field read crosses an intervening pure method call on its base.

#[test]
fn FieldCrossesPureMethodStatement() {

	AssertEliminates(
		"fn f() { let X = A.b; let n = A.len(); g(X); }",

		"fn f() { let n = A.len(); g(A.b); }",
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
