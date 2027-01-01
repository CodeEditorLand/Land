//! # Eliminate::Test::Integration::Support::Transform: Run the elimination transform and return the normalised output.
//!
//! Returns the normalised *original* when no transformation was applied.

pub fn Fn(Source:&str) -> String {

	transform_with(Source, Options::New::Fn())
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
		Norm::Fn as norm,
		TransformWith::Fn as transform_with,
	},
};
