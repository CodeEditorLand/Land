//! # Eliminate::Transform::Test::QuestionMarkInlined: A `?` expression is inlined without a wrap.

#[test]
fn QuestionMarkInlined() {

	AssertEliminates(
		"async fn f() -> Result<(), E> { let X = foo().map_err(|e| e)?; \
		 bar(X); Ok(()) }",
		"async fn f() -> Result<(), E> { bar(foo().map_err(|e| e)?); Ok(()) }",
	);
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
