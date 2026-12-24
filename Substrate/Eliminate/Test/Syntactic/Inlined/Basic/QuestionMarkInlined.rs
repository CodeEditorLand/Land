//! # Eliminate::Test::Syntactic::QuestionMarkInlined: (10) A `?`/method-call initialiser is kept.

#[test]
fn Fn() {
	assert_eliminates(
		"async fn f() -> Result<(), E> { let X = foo().map_err(|e| e)?; \
		 bar(X); Ok(()) }",
		"async fn f() -> Result<(), E> { bar(foo().map_err(|e| e)?); Ok(()) }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
