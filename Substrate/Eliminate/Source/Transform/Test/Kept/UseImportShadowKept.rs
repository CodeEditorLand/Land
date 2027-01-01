//! # Eliminate::Transform::Test::UseImportShadowKept: A block-level `use` import binding the name shadows the outer binding in that block.

#[test]
fn UseImportShadowKept() {

	AssertUnchanged("fn f() { let X = 5; { use other::X; g(X); } }");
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
