//! # Eliminate::Stage::TypeScript::Tests::FunctionMemberKept: A member read of the function object keeps the declaration.

#[test]
fn Fn() {
	assert!(
		Run(
			"function F(): number {\n	return 1;\n}\nexport const N = F.name;\n"
		)
		.is_none(),
		"function name read must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
