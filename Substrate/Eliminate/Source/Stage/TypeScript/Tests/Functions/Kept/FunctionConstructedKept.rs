//! # Eliminate::Stage::TypeScript::Tests::FunctionConstructedKept: A constructed function keeps the declaration: an arrow is not a
//!
//! constructor.

#[test]
fn Fn() {
	assert!(
		Run(
			"function F(): number {\n	return 1;\n}\nexport const X = new F();\n"
		)
		.is_none(),
		"new target must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
