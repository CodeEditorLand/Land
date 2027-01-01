//! # Eliminate::Test::Integration::Support::AssertUnchangedAndCompiles: Assert the input is unchanged AND that the (normalised) input compiles.

pub fn Fn(Input:&str, Preamble:&str, Label:&str) {

	assert_unchanged(Input);

	Compile(
		&format!(
			"#![allow(unused, dead_code, non_snake_case, \
		 non_camel_case_types)]\n{}\n{}",
			Preamble,

			norm(Input)
		),

		Label,
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	CompileSupport::{
		AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles,
		Compile::Fn as Compile,
		ScratchDir::ScratchDirectory as ScratchDir,
	},
	TransformSupport::{
		AssertEliminates::Fn as assert_eliminates,
		AssertUnchanged::Fn as assert_unchanged,
		Norm::Fn as norm,
		Transform::Fn as transform,
		TransformWith::Fn as transform_with,
	},
};
