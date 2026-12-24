//! # Eliminate::Test::Integration::Support::TransformWith: Run the transform with explicit options and return the normalised output,
//!
//! falling back to the normalised original when no change was applied.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::ScratchDir::Struct as ScratchDir;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;

pub fn Fn(Source:&str, ResolvedOptions:Options::Struct) -> String {
	let Text = match Transform::Apply::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
	{
		Some(Text) => Text,

		None => Source.to_string(),
	};

	norm(&Text)
}
