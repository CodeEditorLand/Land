//! # Eliminate::Stage::TypeScript::Tests::TemplateWithExpressionKept: A template literal with an expression is impure and stays adjacent.

#[test]
fn Fn() {
	assert!(
		Run(r#"function f() {
	const X = `a${g()}`;
	h();
	use(X);
}"#)
		.is_none(),
		"template with expression is impure"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
