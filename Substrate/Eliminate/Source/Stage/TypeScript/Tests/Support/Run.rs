//! # Eliminate::Stage::TypeScript::Tests::Support::Run: Run the script inliner on one TypeScript snippet.

pub fn Fn(Source:&str) -> Option<String> {

	crate::Stage::TypeScript::Fn::Fn(
		Source,

		"Test.ts",

		&crate::Contract::Options::Struct::Default(),
	)
	.expect("transform")
	.0
}

use crate::Stage::TypeScript::*;
