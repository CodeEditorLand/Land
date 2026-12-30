//! # Eliminate::Transform::Test::ClosureTypedParamShadowKept: A closure's typed parameter binding the name shadows the outer binding in its body.

#[test]
fn ClosureTypedParamShadowKept() {

	AssertUnchanged("fn f() { let X = 5; apply(|X: i32| g(X)); }");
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
