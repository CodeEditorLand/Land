//! # Eliminate::Test::Integration::Support::AssertUnchanged: Assert the input is not changed by the transform.

pub fn Fn(Input:&str) {

	let ResolvedOptions = Options::New::Fn();

	let Result = Transform::Apply::Preserve::Fn(Input, &ResolvedOptions)
		.expect("transform");

	assert!(
		Result.is_none(),

		"expected no change but got:\n{}",

		Result.unwrap()
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	CompileSupport::{
		AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles,
		AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles,
		Compile::Fn as Compile,
		ScratchDir::ScratchDirectory as ScratchDir,
	},
	TransformSupport::{
		AssertEliminates::Fn as assert_eliminates,
		Norm::Fn as norm,
		Transform::Fn as transform,
		TransformWith::Fn as transform_with,
	},
};
