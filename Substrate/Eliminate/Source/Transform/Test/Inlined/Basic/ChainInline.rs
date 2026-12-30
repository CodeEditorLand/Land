//! # Eliminate::Transform::Test::ChainInline: A chain of bindings collapses to the final value in one run.

#[test]
fn ChainInline() {

	AssertEliminates(
		"fn f() { let A = 1; let B = A; g(B); }",

		"fn f() { g(1); }",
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
