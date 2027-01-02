//! # Syntactic::Test::Library::TypeScript::bind_replaces_placeholders_and_minifies: `Bind::Fn` MUST replace identifier placeholders with the JSON values parsed as JavaScript expressions, leave the same text inside a string literal untouched
//!
//! ## Contract
//!
//! - `Bind::Fn` MUST replace identifier placeholders with the JSON values
//!   parsed as JavaScript expressions, leave the same text inside a string
//!   literal untouched, emit the compact program, and refuse a non-object
//!   binding map or a script that does not parse.

#[test]
fn Fn() {
	let Source = "const message = payload;\n\
		const literal = \"payload\";\n\
		function f() {\n\
			return 1 + 2;\n\
		}\n";

	let Values = serde_json::json!({
		"payload": { "count": 2, "kind": "ok" }
	});

	let Bound = Bind::Fn(Source, &Values).expect("bindings");

	assert!(!Bound.contains('\n'), "minified output has no newlines: {Bound}");

	assert!(
		!Bound.contains("=payload") && !Bound.contains("= payload"),
		"placeholder was bound: {Bound}"
	);

	assert_eq!(
		Bound.matches("payload").count(),
		1,
		"only the string literal keeps the placeholder text: {Bound}"
	);

	assert!(Bound.contains("kind") && Bound.contains("ok"), "{Bound}");

	let Allocator = Allocator::default();

	let Parsed = Parse::Fn::Fn(&Allocator, &Bound, oxc_span::SourceType::mjs());

	assert!(
		Parse::Diagnostics::Fn(&Parsed).is_empty(),
		"bound output must parse: {Bound}"
	);

	assert!(
		Bind::Fn(Source, &serde_json::json!(["payload"])).is_err(),
		"a non-object binding map is refused"
	);

	assert!(
		Bind::Fn("const = ;\n", &serde_json::json!({})).is_err(),
		"an unparsable script is refused"
	);
}

use oxc_allocator::Allocator;
use Syntactic::TypeScript::{Bind, Parse};
