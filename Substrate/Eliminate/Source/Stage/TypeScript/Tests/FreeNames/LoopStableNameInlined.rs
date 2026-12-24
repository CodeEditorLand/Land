//! # Eliminate::Stage::TypeScript::Tests::LoopStableNameInlined: A name that is never rebound is stable enough to move into a loop.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("const A = 1;\nuse(A);\nconst X = A;\nfor (let I = 0; I < 2; I++) {\n	use(X);\n}\n").expect("inlined");

	assert!(!Out.contains("const X"), "got: {Out}");

	assert!(Out.matches("use(A);").count() >= 2, "got: {Out}");
}
