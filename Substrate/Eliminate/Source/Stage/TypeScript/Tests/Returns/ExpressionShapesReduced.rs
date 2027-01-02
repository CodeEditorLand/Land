//! # Eliminate::Stage::TypeScript::Tests::ExpressionShapesReduced: Conditional, logical, awaited, generic and rest shapes reduce and keep their expression text.

#[test]
fn Fn() {
	let Out = Run(concat!(
		"const Add = (X: number): number => {\n\treturn X + 1;\n};\n",
		"const Await = async <T,>(X: T): Promise<T> => {\n\treturn await Load(X);\n};\n",
		"const Pack = (A: number, B = 1, ...Rest: number[]): number[] => {\n\treturn [A, B, ...Rest];\n};\n",
		"const Pick = (Flag: boolean): string => {\n\treturn Flag ? \"a\" : \"b\";\n};\n",
		"const And = (Flag: boolean): string => {\n\treturn Flag && \"a\";\n};\n",
		"const Call = (): number => {\n\treturn Load(1);\n};\n",
		"const Keep = (X: number): number => {\n\treturn X /* keep */ + 1;\n};\n",
	))
	.expect("reduced");

	assert!(Out.contains("const Add = (X: number): number => X + 1;"), "got: {Out}");

	assert!(
		Out.contains("async <T,>(X: T): Promise<T> => await Load(X);"),
		"got: {Out}"
	);

	assert!(
		Out.contains("(A: number, B = 1, ...Rest: number[]): number[] => [A, B, ...Rest];"),
		"got: {Out}"
	);

	assert!(
		Out.contains("Flag ? \"a\" : \"b\";"),
		"got: {Out}"
	);

	assert!(Out.contains("Flag && \"a\";"), "got: {Out}");

	assert!(Out.contains("const Call = (): number => Load(1);"), "got: {Out}");

	assert!(Out.contains("X /* keep */ + 1;"), "got: {Out}");

	assert!(!Out.contains("return"), "got: {Out}");
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
