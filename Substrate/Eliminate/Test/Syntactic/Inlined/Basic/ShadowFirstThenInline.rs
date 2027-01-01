//! # Eliminate::Test::Syntactic::ShadowFirstThenInline: (7) Shadow: first binding used once before the shadow; second used once
//!
//!     after.  Both should be inlined independently.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let X = 1; f(X); let X = 2; g(X); }",

		"fn f() { f(1); g(2); }",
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
