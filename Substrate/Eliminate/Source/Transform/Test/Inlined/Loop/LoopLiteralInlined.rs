//! # Eliminate::Transform::Test::LoopLiteralInlined: A literal read inside a loop is still inlined.

#[test]
fn LoopLiteralInlined() {

	AssertEliminates(
		"fn f() { let X = 5; for item in &collection { process(item, X); } }",

		"fn f() { for item in &collection { process(item, 5); } }",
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
