//! # Eliminate::Stage::TypeScript::Tests::LoopFieldStableInlined: A field read whose base is never used after the declaration may move
//!
//! into a loop.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("const A = { b: 1 };\nuse(A);\nconst X = A.b;\nfor (let I = 0; I < 2; I++) {\n	use(X);\n}\n").expect("inlined");

	assert!(!Out.contains("const X"), "got: {Out}");

	assert!(Out.contains("use(A.b);"), "got: {Out}");
}
