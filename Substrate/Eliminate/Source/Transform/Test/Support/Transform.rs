//! # Eliminate::Transform::Test::Support::Transform: Run the reformatting inliner and render the result, or the unchanged
//!
//! input when nothing moved.

use crate::Contract::Options;

use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

pub fn Fn(Source:&str) -> String {
	crate::Transform::Apply::Run::Fn(Source, &Options::Struct::Default())
		.expect("transform failed")
		.unwrap_or_else(|| {
			let AST:syn::File = syn::parse_str(Source).unwrap();

			prettyplease::unparse(&AST)
		})
}
