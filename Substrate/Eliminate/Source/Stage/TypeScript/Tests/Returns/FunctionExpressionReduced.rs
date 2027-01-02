//! # Eliminate::Stage::TypeScript::Tests::FunctionExpressionReduced: An anonymous single-return function expression and default-export function become arrows.

#[test]
fn Fn() {
	let Out = Run(concat!(
		"export const Out = [1, 2].map(function (N: number): number {\n\treturn N * 2;\n});\n",
		"export default function (A: number): number {\n\treturn A;\n}\n",
	))
	.expect("reduced");

	assert!(
		Out.contains(".map((N: number): number => N * 2)"),
		"got: {Out}"
	);

	assert!(
		Out.contains("export default (A: number): number => A"),
		"got: {Out}"
	);

	assert!(!Out.contains("function"), "got: {Out}");

	assert!(!Out.contains("return"), "got: {Out}");
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
