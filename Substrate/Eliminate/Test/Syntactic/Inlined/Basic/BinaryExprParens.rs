//! # Eliminate::Test::Syntactic::BinaryExprParens: (9) A binary expression initialiser is kept - an operator is not a plain
//!
//!     name.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",

		"fn f() { let _ = Y * (A + B); }",
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
