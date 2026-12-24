//! # Eliminate::Stage::TypeScript::Tests::ExportedDefaultKept: A default export by name is skipped as well.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	assert!(
		Run("const X = 1; export default X;\n").is_none(),
		"default export read must not inline"
	);
}
