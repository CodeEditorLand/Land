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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::ScratchDir::Struct as ScratchDir;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
