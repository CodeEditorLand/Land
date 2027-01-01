//! # Eliminate::Test::Integration::Support::AssertEliminatesAndCompiles: Run the full assertion: (a) transform output matches `Expected`, and
//!
//! (b) the transformed output compiles.
//!
//! `Preamble` is prepended to the transformed source before compilation
//! (use it to define mock types/functions referenced by the snippet).

pub fn Fn(Input: &str, Expected: &str, Preamble: &str, Label: &str) {
	assert_eliminates(Input, Expected);

	Compile(
		&format!(
			"#![allow(unused, dead_code, non_snake_case, \
		 non_camel_case_types)]\n{}\n{}",
			Preamble,
			transform(Input)
		),
		Label,
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	CompileSupport::{
		AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles,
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
