//! # Eliminate::Transform::Test::CloneKeptWhenBaseConsumed: A clone does not cross a consuming method call on its base.

#[test]
fn CloneKeptWhenBaseConsumed() {

	AssertUnchanged("fn f() { let X = A.clone(); let _ = A.unwrap(); g(X); }");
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
