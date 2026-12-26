//! # Eliminate::Transform::Test::CloneCrossesBorrowMethodOnBase: A clone crosses a borrow-only method call on its base.

#[test]
fn CloneCrossesBorrowMethodOnBase() {

	AssertEliminates(
		"fn f() { let X = A.clone(); let n = A.len(); g(X, n); }",

		"fn f() { let n = A.len(); g(A.clone(), n); }",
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
