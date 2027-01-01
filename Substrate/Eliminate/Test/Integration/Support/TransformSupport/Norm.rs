//! # Eliminate::Test::Integration::Support::Norm: Normalise `Source` through prettyplease so whitespace differences are
//!
//! ignored.

pub fn Fn(Source: &str) -> String {
	let Program: syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&Program)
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
		AssertUnchanged::Fn as assert_unchanged,
		Transform::Fn as transform,
		TransformWith::Fn as transform_with,
	},
};
