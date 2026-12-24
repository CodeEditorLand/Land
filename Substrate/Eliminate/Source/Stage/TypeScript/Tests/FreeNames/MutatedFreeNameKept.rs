//! # Eliminate::Stage::TypeScript::Tests::MutatedFreeNameKept: A free name rebound between the declaration and the read keeps the
//!
//! binding: the snapshot value is not what the name reads later.

#[test]
fn Fn() {
	assert!(
		Run("let A = 1;\nconst X = A;\nA = 2;\nexport const Y = X;\n")
			.is_none(),
		"rebound free name must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
