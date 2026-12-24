//! # Eliminate::Stage::TypeScript::Tests::ObjectMemberParenthesised: An object initialiser read through a member expression is parenthesised
//!
//! so it stays an expression rather than a block.

#[test]
fn Fn() {
	let Out = Run("const O = { A: 1 };\nexport const Y = O.A;\n")
		.expect("inlined");

	assert!(Out.contains("({ A: 1 }).A"), "got: {Out}");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
