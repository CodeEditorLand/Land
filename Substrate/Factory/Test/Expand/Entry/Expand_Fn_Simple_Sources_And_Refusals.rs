//! # Factory::Test::Expand::Entry::Expand_Fn_Simple_Sources_And_Refusals: source expansion
//!
//! ## Contract
//!
//! - `Factory::Expand::Entry::Fn` expands global and qualified lexeme calls,
//!   leaves unloaded local macros untouched and refuses unknown shapes and
//!   unlexable source with the path.

#[test]
fn Fn() {

	// Plain Rust with no lexeme call passes through unchanged in meaning.
	let Plain = Factory::Expand::Entry::Fn(
		"pub fn Add(A:i32, B:i32) -> i32 { A + B }",

		&[],

		"probe.rs",
	)
	.expect("plain source expands");

	assert!(Has(&Plain, "A + B"), "{Plain}");

	// Empty source is accepted and stays empty.
	let Empty_Source =
		Factory::Expand::Entry::Fn("", &[], "probe.rs").expect("empty source");

	assert!(Empty_Source.trim().is_empty(), "{Empty_Source:?}");

	// A global lexeme call expands.
	let Out = Factory::Expand::Entry::Fn(
		r#"fn f(P:&serde_json::Value) { let _ = T!(Or(P, "x")); }"#,

		&[],

		"probe.rs",
	)
	.expect("global lexeme expands");

	assert!(!Out.contains("T!("), "{Out}");

	assert!(Has(&Out, ".unwrap_or(\"x\")"), "{Out}");

	// A qualified lexeme path expands too.
	let Qualified = Factory::Expand::Entry::Fn(
		"fn f() -> i32 { Lexeme::T!(Or(Some(1), 0)) }",

		&[],

		"probe.rs",
	)
	.expect("qualified lexeme expands");

	assert!(!Qualified.contains("T!("), "{Qualified}");

	assert!(Has(&Qualified, "(Some(1)).unwrap_or(0)"), "{Qualified}");

	// An unknown local macro name with no table loaded is not a lexeme call:
	// it is left untouched rather than mis-expanded.
	let Unloaded =
		Factory::Expand::Entry::Fn("fn f() { V!(Twice(2)); }", &[], "probe.rs")
			.expect("unloaded local macro passes through");

	assert!(Has(&Unloaded, "V!(Twice(2))"), "{Unloaded}");

	// A loaded local lexeme expands; an unknown shape inside it refuses by name
	// with the authored path.
	let Local = Factory::Local::Compile::Fn(
		r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}"#,
	)
	.expect("local lexemes");

	let Local_Out = Factory::Expand::Entry::Fn(
		"fn f() { let _ = V!(Twice(2)); }",

		&Local,

		"probe.rs",
	)
	.expect("local lexeme expands");

	assert!(!Local_Out.contains("V!("), "{Local_Out}");

	assert!(Has(&Local_Out, "(2) * 2"), "{Local_Out}");

	let Why = Factory::Expand::Entry::Fn(
		"fn f() { let _ = V!(Missing(1)); }",

		&Local,

		"probe.rs",
	)
	.expect_err("unknown shape must refuse");

	assert!(Why.contains("probe.rs"), "{Why}");

	assert!(Why.contains("unknown shape"), "{Why}");

	assert!(Why.contains("Missing"), "{Why}");

	// An unknown global shape refuses with the path, the call name and the
	// shape name.
	let Why = Factory::Expand::Entry::Fn(
		"fn f() { let _ = T!(Nope(1)); }",

		&[],

		"probe.rs",
	)
	.expect_err("unknown global shape must refuse");

	assert!(Why.contains("probe.rs"), "{Why}");

	assert!(Why.contains("unknown shape"), "{Why}");

	assert!(Why.contains("Nope"), "{Why}");

	// Source that cannot be lexed is refused with the path.
	let Why = Factory::Expand::Entry::Fn("fn f() { T!(", &[], "probe.rs")
		.expect_err("unlexable source must refuse");

	assert!(Why.contains("probe.rs"), "{Why}");

	assert!(Why.contains("lex error"), "{Why}");
}

use crate::Support::Has::Fn as Has;
