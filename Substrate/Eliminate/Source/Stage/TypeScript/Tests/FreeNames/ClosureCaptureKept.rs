//! # Eliminate::Stage::TypeScript::Tests::ClosureCaptureKept: A free name captured by a closure is not inlined: the closure would
//!
//! read the live name instead of the declaration-time value.

#[test]
fn Fn() {
	assert!(Run("let A = 1;\nconst X = A;\nconst F = () => X;\nA = 2;\nexport const Y = F();\n").is_none(), "closure capture must not inline");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
