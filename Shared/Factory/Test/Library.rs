//! # Factory tests: authored lexemes expand to ordinary Rust
//!
//! ## What this is
//!
//! Each test expands one authored snippet with `Factory::Expand` and checks
//! the generated source: the lexeme call is gone, the ordinary Rust chain is
//! present, the lexeme imports are pruned, and local lexemes resolve against
//! their crate's `L! { local ... }` block.
//!
//! ## Why it exists
//!
//! The generated `.rs` is the product; a shape that expands to the wrong
//! chain, or a file that keeps a lexeme import, is a compile failure in the
//! generated tree. These tests pin the expansion text, the reference table,
//! the generic declaration parser and the build-time provider hook.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

use Factory::Expand;

use Lexicon::Piece::{Leaf, Piece};

struct Flags;

impl Factory::Provider::Provider for Flags {
	fn Resolve(&self, Key:&str) -> Result<Option<Vec<Piece>>, String> {
		match Key {
			"enabled" => Ok(Some(vec![Piece::Leaf(Leaf::Ident("true"))])),

			_ => Ok(None),
		}
	}
}

fn Expand_Only(Source:&str) -> String {
	Expand::Fn(Source, &[], "test.rs").expect("expansion")
}

#[test]
fn named_shape_expands_and_import_is_pruned() {
	let Source = r#"//! doc
use Factory::T;

fn f(Param:&serde_json::Value) -> &str {
	T!(Texted(Param, "commandId", ""))
}
"#;

	let Out = Expand_Only(Source);

	assert!(!Out.contains("use Factory::T"), "{Out}");

	assert!(!Out.contains("T!("), "{Out}");

	assert!(
		Out.contains(
			"(Param).get(\"commandId\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);

	assert!(Out.starts_with("//! doc"), "{Out}");
}

#[test]
fn pipe_form_expands() {
	let Source = r#"fn f(Param:&serde_json::Value) {
	let _ = T!(Param |> Key("value") |> Texted |> Or(""));
}
"#;

	let Out = Expand_Only(Source);

	assert!(
		Out.contains(
			"(Param).get(\"value\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);
}

#[test]
fn local_lexeme_expands_and_nested_import_is_pruned() {
	let Local_Source = r#"
use Lexicon::L;

L! {
	local V

	shape Alias_Text(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
	};
}

pub(crate) use V;
"#;

	let Local = Factory::Local::Fn(Local_Source).expect("local lexemes");

	let Source = r#"use crate::{Runtime::Host, Template::V, dev_log};

fn f(Parameter:&serde_json::Value) -> &str {
	V!(Alias_Text(Parameter, "channel", "name", "?"))
}
"#;

	let Out = Expand::Fn(Source, &Local, "test.rs").expect("expansion");

	assert!(!Out.contains("Template::V"), "{Out}");

	assert!(!Out.contains("V!("), "{Out}");

	assert!(
		Out.contains(
			"(Parameter).get(\"channel\").or_else(|| \
			 (Parameter).get(\"name\")).and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"?\")"
		),
		"{Out}"
	);
}

#[test]
fn reference_is_derived_from_the_tables() {
	let Reference = Factory::Reference();

	assert!(
		Reference.contains("| 1 | `Texted` | `Value, Key, Fallback` |"),
		"{Reference}"
	);

	assert!(
		Reference.contains("Key(Key) |> Texted |> Or(Fallback)"),
		"{Reference}"
	);

	assert!(Reference.contains("T!(Digest(Prior, Key))"), "{Reference}");

	assert!(Reference.contains("Atom: Key(Key), First, Texted"), "{Reference}");
}

#[test]
fn provider_bind_resolves_at_build_time() {
	let Source = r#"//! doc
use Factory::T;

fn f() -> bool {
	T!(Bind("enabled"))
}
"#;

	let Out = Factory::Expand::With(Source, &[], "test.rs", &Flags)
		.expect("expansion");

	assert!(!Out.contains("T!("), "{Out}");

	assert!(Out.contains("true"), "{Out}");
}

#[test]
fn missing_provider_bind_refuses_by_key() {
	let Source = r#"fn f() -> bool {
	T!(Bind("absent"))
}
"#;

	let Why = Factory::Expand::With(Source, &[], "test.rs", &Flags)
		.expect_err("missing bind must refuse");

	assert!(Why.contains("no provider value"), "{Why}");

	assert!(Why.contains("absent"), "{Why}");
}

#[test]
fn declaration_parses_kind_name_and_fields() {
	let Source = r#"
Declare! {
	Flag Alpha {
		Enabled: "yes",
		Count: 3,
	}
}
"#;

	let Rows = Factory::Declaration::All(Source).expect("declarations");

	assert_eq!(Rows.len(), 1, "{Rows:?}");

	let One = &Rows[0];

	assert_eq!(One.Kind, "Flag");

	assert_eq!(One.Name, "Alpha");

	assert_eq!(
		One.Field,
		vec![
			Factory::Declaration::Binding {
				Name:String::from("Enabled"),
				Value:String::from("\"yes\""),
			},
			Factory::Declaration::Binding {
				Name:String::from("Count"),
				Value:String::from("3"),
			},
		]
	);
}
