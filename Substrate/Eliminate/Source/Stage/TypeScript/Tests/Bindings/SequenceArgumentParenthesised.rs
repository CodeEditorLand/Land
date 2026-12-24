//! # Eliminate::Stage::TypeScript::Tests::SequenceArgumentParenthesised: A sequence initialiser is parenthesised in argument position.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("const X = (a(), b);\nuse(X);\n").expect("inlined");

	assert!(Out.contains("use((a(), b))"), "got: {Out}");
}
