//! # Eliminate::Stage::TypeScript::Tests::AsyncFunctionInlined: An async function keeps its async arrow.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	let Out = Run("async function Load(): Promise<number> {\n	return 1;\n}\nconst Out = Load();\n").expect("inlined");

	assert!(Out.contains("async (): Promise<number> =>"), "got: {Out}");
}
