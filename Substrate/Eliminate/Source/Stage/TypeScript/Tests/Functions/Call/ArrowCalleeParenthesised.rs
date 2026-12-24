//! # Eliminate::Stage::TypeScript::Tests::ArrowCalleeParenthesised: An arrow initialiser called at its use site is parenthesised.

#[test]
fn Fn() {
	let Out =
		Run("const F = (X: number) => X + 1;\nexport const Y = F(2);\n")
			.expect("inlined");

	assert!(Out.contains("((X: number) => X + 1)(2)"), "got: {Out}");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
