//! # Eliminate::Transform::Test::FieldKeptWhenBaseMutated: A field read does not cross a write to its base.

#[test]
fn FieldKeptWhenBaseMutated() {

	AssertUnchanged("fn f() { let X = A.b; A.b = 2; g(X); }");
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
