//! # Eliminate::Transform::Test::ClosureCloneUnusedBaseInlined: A clone whose base is never used after the declaration may move into a
//!
//! closure.

#[test]
fn ClosureCloneUnusedBaseInlined() {

	AssertEliminates(
		"fn f() { let X = A.clone(); call(|| g(X)); }",

		"fn f() { call(|| g(A.clone())); }",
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
