//! # Factory::Test::Library::Shape::Shape_Expansions_Parse_As_Rust: representative expansions of alias, value, fallible and control-flow shapes MUST parse as a valid Rust file through `syn`, leaving no `T!` invocation behind
//!
//! ## Contract
//!
//! - Representative expansions of alias, value, fallible and control-flow
//!   shapes MUST parse as a valid Rust file through `syn`, leaving no `T!`
//!   invocation behind and preserving the authored item count.

#[test]
fn Fn() {
	let Out = Expand_Only(
		r#"use Factory::T;

fn Alias(Value:&serde_json::Value) -> String {
	T!(Alias_Owned(Value, "label", "Label", ""))
}

fn Fallible(Value:Option<u32>) -> anyhow::Result<u32> {
	Ok(T!(Require_Anyhow(Value, "missing")))
}

fn Control(Result:Result<u32, String>) -> u32 {
	T!(Take_Ok_Or(Result, Value, _, 0))
}
"#,
	);

	assert!(!Out.contains("T!("), "{Out}");

	let Parsed = Parses(&Out);

	let Functions = Parsed
		.items
		.iter()
		.filter(|Each| matches!(Each, syn::Item::Fn(_)))
		.count();

	assert_eq!(Functions, 3, "{Out}");
}

use crate::Support::{Expand_Only::Fn as Expand_Only, Parses::Fn as Parses};
