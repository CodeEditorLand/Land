//! # Eliminate::Stage::TypeScript::Tests::DefaultInitializerKept: Non-adjacent, multi-use, mutated, named-export, non-last-declarator and commented declarations keep their initializer.

#[test]
fn Fn() {
	assert!(
		Run("const X = Make();\nwork();\nexport default X;\n").is_none(),

		"non-adjacent declaration must be kept"
	);

	assert!(
		Run("const X = Make();\nuse(X);\nexport default X;\n").is_none(),

		"multi-use binding must be kept"
	);

	assert!(
		Run("let X = Make();\nX = Other();\nexport default X;\n").is_none(),

		"mutated binding must be kept"
	);

	assert!(
		Run("const X = Make();\nexport { X };\n").is_none(),

		"named export must keep the declaration"
	);

	assert!(
		Run("const X = Make(), Y = 2;\nexport default X;\n").is_none(),

		"non-last declarator must be kept"
	);

	assert!(
		Run("const /* why */ X = Make();\nexport default X;\n").is_none(),

		"inline comment must keep the declaration"
	);
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
