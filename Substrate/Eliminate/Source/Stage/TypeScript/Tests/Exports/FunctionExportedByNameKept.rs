//! # Eliminate::Stage::TypeScript::Tests::FunctionExportedByNameKept: A function exported by name keeps the declaration.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	assert!(
		Run("function F(): number {\n	return 1;\n}\nexport { F };\n")
			.is_none(),
		"exported name must not inline"
	);
}
