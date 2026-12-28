//! # Eliminate::Transform::Test::CloneKeptWhenShadowed: A clone does not cross a shadow of its base.

#[test]
fn CloneKeptWhenShadowed() {

	AssertUnchanged(
		"fn f() { let X = A.clone(); let A = other; take(A); take2(A); g(X); }",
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
