//! # Eliminate::Test::Integration::Support::TransformWith: Run the transform with explicit options and return the normalised output,
//!
//! falling back to the normalised original when no change was applied.

pub fn Fn(
	Source: &str,

	ResolvedOptions: Options::ContractOptionsRow,
) -> String {
	let Text = match Transform::Apply::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
	{
		Some(Text) => Text,

		None => Source.to_string(),
	};

	norm(&Text)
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
		Transform::Fn as transform,
	},
};
