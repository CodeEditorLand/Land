//! # Eliminate::Stage::TypeScript::Tests::ExportedAliasKept: An aliased export specifier is the same case as a plain one.

#[test]
fn Fn() {
	assert!(
		Run("const X = 1; export { X as default };\n").is_none(),
		"export alias read must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
