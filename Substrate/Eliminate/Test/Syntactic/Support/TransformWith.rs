//! # Eliminate::Test::Syntactic::Support::TransformWith: Run the transform with explicit options and normalise the result.

pub fn Fn(
	Source: &str,

	ResolvedOptions: Options::ContractOptionsRow,
) -> String {
	norm(&match Transform::Apply::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
	{
		Some(Text) => Text,

		None => Source.to_string(),
	})
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
};
