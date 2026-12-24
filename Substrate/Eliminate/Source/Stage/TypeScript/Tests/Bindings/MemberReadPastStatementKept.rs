//! # Eliminate::Stage::TypeScript::Tests::MemberReadPastStatementKept: A member read does not move past an intervening statement.

#[test]
fn Fn() {
	assert!(
		Run(r#"function f() {
	const X = obj.a;
	mutate();
	use(X);
}"#)
		.is_none(),
		"member read must stay adjacent"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
