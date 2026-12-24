//! # Eliminate::Test::Syntactic::Support::TransformWith: Run the transform with explicit options and normalise the result.

pub fn Fn(Source:&str, ResolvedOptions:Options::Struct) -> String {
	norm(&match Transform::Apply::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
	{
		Some(Text) => Text,

		None => Source.to_string(),
	})
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
