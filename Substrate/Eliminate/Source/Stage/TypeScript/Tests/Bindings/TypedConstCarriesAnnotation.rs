//! # Eliminate::Stage::TypeScript::Tests::TypedConstCarriesAnnotation: A typed binding carries its annotation into the replacement.

#[test]
fn Fn() {
	let Out = Run("function f() { const X: number = 5; g(X); }\n")
		.expect("inlined");

	assert!(Out.contains("(5 satisfies number)"), "got: {Out}");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
