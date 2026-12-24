//! # Eliminate::Stage::TypeScript::Tests::ExportedSpecifierKept: A binding whose only read is an export specifier is not inlined:
//!
//! `export { 1 }` is not valid syntax.

#[test]
fn Fn() {
	assert!(
		Run("var X = 1; export { X };\n").is_none(),
		"export specifier read must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
