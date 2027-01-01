//! # Factory::Test::Library::Shape::Alias_Shapes_Expand: alias shapes
//!
//! ## Contract
//!
//! - `Alias_Text`, `Alias_Owned`, `Alias_Number` and `Alias_Valued` expand to
//!   read the primary key, fall back to the secondary key, convert with the
//!   documented JSON reader and use the supplied fallback.

#[test]
fn Fn() {

	let Text = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> &str {
	T!(Alias_Text(V, "scmId", "scm_id", ""))
}"#,
	);

	assert!(
		Has(
			&Text,

			"(V).get(\"scmId\").or_else(|| (V).get(\"scm_id\")).\
			 and_then(::serde_json::Value::as_str).unwrap_or(\"\")"
		),

		"{Text}"
	);

	let Owned = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> String {
	T!(Alias_Owned(V, "label", "Label", ""))
}"#,
	);

	assert!(
		Has(
			&Owned,

			"(V).get(\"label\").or_else(|| (V).get(\"Label\")).\
			 and_then(::serde_json::Value::as_str).unwrap_or(\"\").to_string()"
		),

		"{Owned}"
	);

	let Number = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> u64 {
	T!(Alias_Number(V, "id", "ID", 0))
}"#,
	);

	assert!(
		Has(
			&Number,

			"(V).get(\"id\").or_else(|| (V).get(\"ID\")).\
			 and_then(::serde_json::Value::as_u64).unwrap_or(0)"
		),

		"{Number}"
	);

	let Valued = Expand_Only(
		r#"fn f(V:&serde_json::Value) -> serde_json::Value {
	T!(Alias_Valued(V, "uri", "URI", serde_json::Value::Null))
}"#,
	);

	assert!(
		Has(
			&Valued,

			"(V).get(\"uri\").or_else(|| (V).get(\"URI\")).cloned().\
			 unwrap_or(serde_json::Value::Null)"
		),

		"{Valued}"
	);
}

use crate::Support::{Expand_Only::Fn as Expand_Only, Has::Fn as Has};
