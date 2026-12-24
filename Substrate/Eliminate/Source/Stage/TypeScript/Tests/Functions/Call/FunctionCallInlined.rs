//! # Eliminate::Stage::TypeScript::Tests::FunctionCallInlined: A single-use function declaration is inlined as an arrow at its call.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("function Double(A: number): number {\n	return A * 2;\n}\nconst Out = Double(3);\n").expect("inlined");

	assert!(!Out.contains("function Double"), "declaration kept: {Out}");

	assert!(Out.contains("(A: number): number =>"), "got: {Out}");

	assert!(Out.contains(")(3)"), "call args kept: {Out}");
}
