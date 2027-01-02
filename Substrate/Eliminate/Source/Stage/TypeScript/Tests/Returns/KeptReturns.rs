//! # Eliminate::Stage::TypeScript::Tests::KeptReturns: Comments, multiple returns, this, recursion, named expressions and constructed functions keep their return.

#[test]
fn Fn() {
	assert!(
		Run("const F = (X: number): number => {\n\t// keep\n\treturn X;\n};\n")
			.is_none(),

		"comment body must not reduce"
	);

	assert!(
		Run("const F = (X: number): number => {\n\tif (X) return 1;\n\treturn 2;\n};\n")
			.is_none(),

		"multiple returns must not reduce"
	);

	assert!(
		Run("const F = function (): number {\n\treturn this.X;\n};\n").is_none(),

		"this body must not become an arrow"
	);

	assert!(
		Run("const F = function (): number {\n\treturn new.target;\n};\n")
			.is_none(),

		"new.target body must not become an arrow"
	);

	assert!(
		Run("const F = function Inner(): number {\n\treturn Inner();\n};\n")
			.is_none(),

		"named function expression must not become an arrow"
	);

	assert!(
		Run("const F = function (): number {\n\treturn 1;\n};\nconst A = new F();\nconst B = F();\n")
			.is_none(),

		"constructed function must not become an arrow"
	);
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
