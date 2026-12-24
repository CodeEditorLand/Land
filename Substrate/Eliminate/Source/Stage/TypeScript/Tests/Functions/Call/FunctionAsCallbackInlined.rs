//! # Eliminate::Stage::TypeScript::Tests::FunctionAsCallbackInlined: A function used once as a callback is inlined as an arrow argument.

#[test]
fn Fn() {
	let Out = Run("function Double(N: number): number {\n	return N * 2;\n}\nexport const Out = [1, 2].map(Double);\n").expect("inlined");

	assert!(Out.contains(".map(((N: number): number =>"), "got: {Out}");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
