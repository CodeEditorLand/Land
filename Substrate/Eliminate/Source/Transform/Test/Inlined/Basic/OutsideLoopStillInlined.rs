//! # Eliminate::Transform::Test::OutsideLoopStillInlined: A literal binding read outside any loop is still inlined.

#[test]
fn OutsideLoopStillInlined() {

	AssertEliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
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
