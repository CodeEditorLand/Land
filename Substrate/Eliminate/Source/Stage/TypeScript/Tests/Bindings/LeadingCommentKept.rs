//! # Eliminate::Stage::TypeScript::Tests::LeadingCommentKept: A leading comment block keeps the binding by default.

#[test]
fn Fn() {
	assert!(
		Run("// why\nconst X = 5;\nexport const Y = X;\n").is_none(),
		"leading comment must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
