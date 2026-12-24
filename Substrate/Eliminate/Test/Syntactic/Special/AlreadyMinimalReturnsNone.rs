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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
