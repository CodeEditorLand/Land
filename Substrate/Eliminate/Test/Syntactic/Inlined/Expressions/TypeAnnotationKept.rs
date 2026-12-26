//! # Eliminate::Test::Syntactic::TypeAnnotationKept: (16) Type annotation on the let binding is kept: the annotation is not
//!
//!      carried to the use site.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let X: i32 = 5; g(X); }",

		"fn f() { g({ let Eliminated: i32 = 5; Eliminated }); }",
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
