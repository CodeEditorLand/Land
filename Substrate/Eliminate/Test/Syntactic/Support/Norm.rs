//! # Eliminate::Test::Syntactic::Support::Norm: Normalise `Source` through prettyplease so whitespace differences are
//!
//! ignored.

pub fn Fn(Source: &str) -> String {
	let Program: syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&Program)
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
