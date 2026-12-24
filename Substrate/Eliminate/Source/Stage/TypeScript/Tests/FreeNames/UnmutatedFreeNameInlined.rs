//! # Eliminate::Stage::TypeScript::Tests::UnmutatedFreeNameInlined: An unmutated free name is still inlined (the constant itself folds
//!
//! first, so the read receives the literal).

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("const A = 1;\nconst X = A;\nexport const Y = X;\n")
		.expect("inlined");

	assert!(Out.contains("export const Y = 1;"), "got: {Out}");
}
