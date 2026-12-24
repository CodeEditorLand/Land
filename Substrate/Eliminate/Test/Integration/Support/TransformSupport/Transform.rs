//! # Eliminate::Test::Integration::Support::Transform: Run the elimination transform and return the normalised output.
//!
//! Returns the normalised *original* when no transformation was applied.

pub fn Fn(Source:&str) -> String {
	transform_with(Source, Options::Struct::Default())
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::ScratchDir::Struct as ScratchDir;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;
