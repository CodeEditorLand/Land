//! # Eliminate::Stage::TypeScript::Tests::ShadowedFunctionKept: A function whose body reads an outer name that the call site's scope
//!
//! shadows is not inlined: the arrow would resolve to the shadow.

#[test]
fn Fn() {
	assert!(
		Run("const A = 1;\nuse(A);\nfunction F(): number {\n	return A;\n}\nexport function G(): number {\n	const A = 2;\n	return F();\n}\n").is_none(),

		"shadowed free name in a function body must not inline"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
