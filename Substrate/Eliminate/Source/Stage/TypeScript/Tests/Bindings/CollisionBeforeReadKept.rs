//! # Eliminate::Stage::TypeScript::Tests::CollisionBeforeReadKept: A free name mentioned before the read refuses the splice.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	assert!(
		Run(r#"function f(A: any) {
	const X = A.b;
	g(A, X);
}"#)
		.is_none(),
		"A is read before X"
	);
}
