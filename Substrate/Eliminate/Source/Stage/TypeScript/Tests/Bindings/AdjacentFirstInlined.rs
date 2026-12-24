//! # Eliminate::Stage::TypeScript::Tests::AdjacentFirstInlined: An impure initialiser used first in the next statement is inlined.

#[test]
fn Fn() {
	assert!(
		Run(r#"function f(Here: string) {
	const Name = process.platform === "win32" ? "Rest.exe" : "Rest";
	return join(Here, Name);
}"#)
		.expect("inlined")
		.contains("join(Here, process.platform")
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
