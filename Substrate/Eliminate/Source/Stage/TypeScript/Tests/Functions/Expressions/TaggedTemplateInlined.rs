//! # Eliminate::Stage::TypeScript::Tests::TaggedTemplateInlined: A tagged template used once is inlined into the next statement.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("const Value = tag`x`;\nexport const Out = Value;\n")
		.expect("inlined");

	assert!(Out.contains("export const Out = tag`x`;"), "got: {Out}");
}
