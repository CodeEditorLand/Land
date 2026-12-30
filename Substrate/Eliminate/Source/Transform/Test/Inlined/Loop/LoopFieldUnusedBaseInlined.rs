//! # Eliminate::Transform::Test::LoopFieldUnusedBaseInlined: A field read whose base is never used after the declaration may move into
//!
//! a loop.

#[test]
fn LoopFieldUnusedBaseInlined() {

	AssertEliminates(
		"fn f() { let X = A.b; for item in &collection { process(item, X); } }",

		"fn f() { for item in &collection { process(item, A.b); } }",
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
