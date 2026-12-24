//! # Eliminate::Stage::TypeScript::Tests::LoaderLoopKept: An impure initialiser does not move past an intervening statement.

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;

#[test]
fn Fn() {
	assert!(
		Run(r#"function f() {
	const _t0 = performance.now();
	console.log("start");
	console.log("done in " + (performance.now() - _t0));
}"#)
		.is_none(),
		"impure read after another statement"
	);
}
