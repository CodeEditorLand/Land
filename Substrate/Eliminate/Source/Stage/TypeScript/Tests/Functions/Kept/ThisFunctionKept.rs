//! # Eliminate::Stage::TypeScript::Tests::ThisFunctionKept: A body that reads `this` cannot move into an arrow.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	assert!(
		Run(
			"function F(): number {\n	return this.X;\n}\nconst Out = F();\n"
		)
		.is_none(),
		"this body must not inline"
	);
}
