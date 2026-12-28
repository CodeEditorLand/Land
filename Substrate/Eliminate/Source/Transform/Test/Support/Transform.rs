//! # Eliminate::Transform::Test::Support::Transform: Run the reformatting inliner and render the result, or the unchanged
//!
//! input when nothing moved.

pub fn Fn(Source:&str) -> String {

	crate::Transform::Apply::Run::Fn(Source, &Options::Struct::Default())
		.expect("transform failed")
		.unwrap_or_else(|| {
			let AST:syn::File = syn::parse_str(Source).unwrap();

			prettyplease::unparse(&AST)
		})
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
	},
};
