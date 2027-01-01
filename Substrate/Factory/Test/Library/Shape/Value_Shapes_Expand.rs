//! # Factory::Test::Library::Shape::Value_Shapes_Expand: value-reading shapes
//!
//! ## Contract
//!
//! - `Text_Value`, `Path_Value`, `Text_Nested`, `Bytes` and `URI_Value` expand
//!   to their documented JSON and path readers.

#[test]
fn Fn() {

	let Text_Value = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> &str {
	T!(Text_Value(V, "value"))
}"#,
	);

	assert!(
		Has(
			&Text_Value,

			"(V).as_str().or_else(|| (V).get(\"value\").\
			 and_then(::serde_json::Value::as_str)).unwrap_or(\"\")"
		),

		"{Text_Value}"
	);

	let Path_Value = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> &str { T!(Path_Value(V)) }"#,
	);

	assert!(
		Has(
			&Path_Value,

			"(V).as_str().or_else(|| (V).get(\"path\").\
			 and_then(::serde_json::Value::as_str)).unwrap_or(\"\")"
		),

		"{Path_Value}"
	);

	let Text_Nested = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> &str {
	T!(Text_Nested(V, "label"))
}"#,
	);

	assert!(
		Has(
			&Text_Nested,

			"(V).get(\"label\").and_then(|Each| Each.get(\"value\").or(Some(Each))).\
			 and_then(::serde_json::Value::as_str).unwrap_or(\"\")"
		),

		"{Text_Nested}"
	);

	let Bytes = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> Vec<u8> { T!(Bytes(V, "data")) }"#,
	);

	assert!(
		Has(
			&Bytes,

			"(V).get(\"data\").and_then(::serde_json::Value::as_array).\
			 map(|A| A.iter().filter_map(|B| B.as_u64().map(|N| N as u8)).collect()).\
			 unwrap_or_default()"
		),

		"{Bytes}"
	);

	let URI = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> String { T!(URI_Value(V)) }"#,
	);

	assert!(Has(&URI, "eq_ignore_ascii_case(\"file:\")"), "{URI}");

	assert!(Has(&URI, "strip_prefix(\"//\")"), "{URI}");

	assert!(Has(&URI, "from_utf8_lossy"), "{URI}");

	assert!(Has(&URI, "MAIN_SEPARATOR"), "{URI}");
}

use crate::Support::{Expand_Only::Fn as Expand_Only, Has::Fn as Has};
