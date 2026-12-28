//! # Eliminate::Transform::Test::ClosureCaptureKept: The closure value itself is single-use and inlines; the binding it
//!
//! captures (`X = heavy()`) is not moved into the closure body.

#[test]
fn ClosureCaptureKept() {

	AssertEliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",

		"fn f() { let X = heavy(); call(move || X); }",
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
