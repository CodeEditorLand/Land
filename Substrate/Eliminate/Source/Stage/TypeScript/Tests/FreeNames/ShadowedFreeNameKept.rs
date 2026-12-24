//! # Eliminate::Stage::TypeScript::Tests::ShadowedFreeNameKept: A free name shadowed by an inner declaration before the read keeps the
//!
//! binding: the inlined read would resolve to the shadow.

#[test]
fn Fn() {
	assert!(
		Run(
			"const A = 1;\nconst X = A;\nuse(A);\n{\n	const A = 2;\n	use(X);\n}\n"
		)
		.is_none(),
		"shadowed free name must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
