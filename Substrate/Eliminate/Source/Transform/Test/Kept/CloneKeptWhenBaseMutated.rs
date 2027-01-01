//! # Eliminate::Transform::Test::CloneKeptWhenBaseMutated: A clone does not cross a mutating method call on its base.

#[test]
fn CloneKeptWhenBaseMutated() {

	AssertUnchanged("fn f() { let X = A.clone(); A.push(1); g(X); }");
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
