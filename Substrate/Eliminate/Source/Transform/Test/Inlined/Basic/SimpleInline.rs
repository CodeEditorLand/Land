//! # Eliminate::Transform::Test::SimpleInline: A single-use literal binding is replaced at its read.

#[test]
fn SimpleInline() {

	AssertEliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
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
