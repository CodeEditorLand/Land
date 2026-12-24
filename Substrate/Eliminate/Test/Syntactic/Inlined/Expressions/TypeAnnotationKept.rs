//! # Eliminate::Test::Syntactic::TypeAnnotationKept: (16) Type annotation on the let binding is kept: the annotation is not
//!
//!      carried to the use site.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let X: i32 = 5; g(X); }",
		"fn f() { g({ let Eliminated: i32 = 5; Eliminated }); }",
	);
}
