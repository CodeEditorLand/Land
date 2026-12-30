//! # Eliminate::Transform::Test::MultiUseKept: A binding read by two statements is kept.

#[test]
fn MultiUseKept() {

	AssertUnchanged("fn f() { let X = foo(); bar(X); baz(X); }");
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
