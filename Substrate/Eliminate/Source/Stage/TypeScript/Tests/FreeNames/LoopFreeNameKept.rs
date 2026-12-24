//! # Eliminate::Stage::TypeScript::Tests::LoopFreeNameKept: A free name read inside a loop is not inlined when it is rebound.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	assert!(Run("let A = 1;\nconst X = A;\nuse(A);\nA = 2;\nfor (let I = 0; I < 2; I++) {\n	use(X);\n}\n").is_none(), "loop free name must not inline");
}
