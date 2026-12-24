//! # Eliminate::Stage::TypeScript::Tests::FunctionDeclarationCommentKept: A comment between the signature and the body keeps the declaration.

#[test]
fn Fn() {
	assert!(
		Run("function F(A: number) /* why */: number {\n	return A;\n}\nconst Out = F(1);\n").is_none(),

		"function signature comment must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
