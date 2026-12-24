//! # Eliminate::Stage::TypeScript::Tests::DeclarationCommentKept: A comment inside the declaration outside the carried initialiser keeps
//!
//! the binding.

#[test]
fn Fn() {
	assert!(
		Run("const X /* note */ = 5;\nexport const Y = X;\n").is_none(),
		"declaration comment must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
