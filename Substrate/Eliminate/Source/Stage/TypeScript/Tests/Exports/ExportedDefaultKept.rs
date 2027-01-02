//! # Eliminate::Stage::TypeScript::Tests::ExportedDefaultKept: A default export by name whose declaration is not adjacent keeps the declaration.

#[test]
fn Fn() {
	assert!(
		Run("const X = 1;\nwork();\nexport default X;\n").is_none(),
		"non-adjacent default export initializer must not inline"
	);
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
