//! # Eliminate::Stage::TypeScript::Tests::ExportedFunctionKept: An exported function keeps its name.

#[test]
fn Fn() {
	assert!(
		Run(
			"export function F(): number {\n	return 1;\n}\nconst Out = F();\n"
		)
		.is_none(),
		"exported function must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
