//! # Eliminate::Test::Syntactic::Support::Norm: Normalise `Source` through prettyplease so whitespace differences are
//!
//! ignored.

pub fn Fn(Source:&str) -> String {
	let Program:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&Program)
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
