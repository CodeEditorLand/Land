//! # Eliminate::Stage::TypeScript::Tests::ExportInitialiserInlined: A read inside an exported declaration's initialiser is ordinary.

#[test]
fn Fn() {
	let Out = Run("const Intern = 42;\nexport const Export = Intern;\n")
		.expect("inlined");

	assert!(Out.contains("export const Export = 42;"), "got: {Out}");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
