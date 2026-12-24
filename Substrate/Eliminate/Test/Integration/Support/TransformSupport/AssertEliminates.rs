//! # Eliminate::Test::Integration::Support::AssertEliminates: Assert the transformation output matches `Expected`.

pub fn Fn(Input:&str, Expected:&str) {
	assert_eq!(transform(Input), norm(Expected));
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::ScratchDir::Struct as ScratchDir;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;
