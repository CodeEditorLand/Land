//! # Eliminate::Transform::Test::Support::Normalise: Render one source through `prettyplease` so expectations compare like
//!
//! with like.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

pub fn Fn(Source:&str) -> String {
	let AST:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&AST)
}
