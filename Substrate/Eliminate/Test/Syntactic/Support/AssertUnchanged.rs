//! # Eliminate::Test::Syntactic::Support::AssertUnchanged: Assert the transform returns no replacement for the input.

pub fn Fn(Input:&str) {

	let Result =
		Transform::Apply::Preserve::Fn(Input, &Options::Struct::Default())
			.expect("transform");

	assert!(
		Result.is_none(),

		"expected no change but got:\n{}",

		Result.unwrap()
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
