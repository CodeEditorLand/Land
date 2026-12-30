//! # Eliminate::Transform::Test::NestedFnParameterShadowKept: A nested `fn` item is its own scope; its parameter named like the outer binding is not that binding.

#[test]
fn NestedFnParameterShadowKept() {

	AssertUnchanged("fn f() { let X = 5; fn helper(X: i32) { g(X); } }");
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
