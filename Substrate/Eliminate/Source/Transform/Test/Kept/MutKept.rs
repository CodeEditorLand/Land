//! # Eliminate::Transform::Test::MutKept: A `mut` binding is kept even when it is read once.

#[test]
fn MutKept() { AssertUnchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
