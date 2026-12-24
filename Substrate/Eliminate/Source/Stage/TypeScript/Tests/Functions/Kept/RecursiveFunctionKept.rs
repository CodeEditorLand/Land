//! # Eliminate::Stage::TypeScript::Tests::RecursiveFunctionKept: A recursive function is not inlined into itself.

#[test]
fn Fn() {
	assert!(
		Run("function F(): number {\n	return F();\n}\nconst Out = F();\n")
			.is_none(),
		"recursive call must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
