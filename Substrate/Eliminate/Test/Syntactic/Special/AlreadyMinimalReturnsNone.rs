//! # Eliminate::Test::Syntactic::AlreadyMinimalReturnsNone: (17) A file with no single-use variables returns `None` (no write needed).

#[test]
fn Fn() {

	assert!(
		Transform::Apply::Preserve::Fn(
			"fn f() { let X = foo(); bar(X); baz(X); }",

			&Options::Struct::Default()
		)
		.unwrap()
		.is_none()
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
