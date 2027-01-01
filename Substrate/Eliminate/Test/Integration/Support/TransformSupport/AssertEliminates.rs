//! # Eliminate::Test::Integration::Support::AssertEliminates: Assert the transformation output matches `Expected`.

pub fn Fn(Input: &str, Expected: &str) {
	assert_eq!(transform(Input), norm(Expected));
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
		AssertUnchanged::Fn as assert_unchanged,
		Norm::Fn as norm,
		Transform::Fn as transform,
		TransformWith::Fn as transform_with,
	},
};
