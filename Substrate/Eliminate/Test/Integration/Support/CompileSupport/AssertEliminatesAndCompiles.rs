//! # Eliminate::Test::Integration::Support::AssertEliminatesAndCompiles: Run the full assertion: (a) transform output matches `Expected`, and
//!
//! (b) the transformed output compiles.
//!
//! `Preamble` is prepended to the transformed source before compilation
//! (use it to define mock types/functions referenced by the snippet).

pub fn Fn(
	Input:&str,

	Expected:&str,

	Preamble:&str,

	Label:&str,
) {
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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::ScratchDir::Struct as ScratchDir;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;
