//! # Eliminate::Transform::Test::Support::Normalise: Render one source through `prettyplease` so expectations compare like
//!
//! with like.

pub fn Fn(Source: &str) -> String {
	let AST: syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&AST)
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Transform::Fn as Transform,
	},
};
