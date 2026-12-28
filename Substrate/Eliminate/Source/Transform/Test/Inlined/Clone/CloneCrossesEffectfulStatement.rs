//! # Eliminate::Transform::Test::CloneCrossesEffectfulStatement: A clone crosses an effectful statement that does not touch its base.

#[test]
fn CloneCrossesEffectfulStatement() {

	AssertEliminates(
		"fn f() { let X = A.clone(); log(); g(X); }",

		"fn f() { log(); g(A.clone()); }",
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
