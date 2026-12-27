//! # Factory::Test::Library::Shape::Extraction_Shapes_Expand: extraction shapes
//!
//! ## Contract
//!
//! - `Child`, `Owned`, `Valued`, `Flagged`, `Numbered`, `First`, `Or_Else`,
//!   `Clone`, `Default` and `Texted_List` MUST expand to the same ordinary Rust
//!   chains the hand-written `serde_json::Value` extraction used.

#[test]
fn Fn() {
	let Texted = Expand_Only(
		r#"fn f(Param:&serde_json::Value) -> &str { T!(Texted(Param, "k", "")) }"#,
	);

	assert!(
		Has(
			&Texted,
			"(Param).get(\"k\").and_then(::serde_json::Value::as_str).unwrap_or(\"\")"
		),
		"{Texted}"
	);

	let Owned = Expand_Only(
		r#"fn f(Param:&serde_json::Value) -> String { T!(Owned(Param, "k", "")) }"#,
	);

	assert!(
		Has(
			&Owned,
			".and_then(::serde_json::Value::as_str).unwrap_or(\"\").to_string()"
		),
		"{Owned}"
	);

	let Numbered = Expand_Only(
		r#"fn f(Param:&serde_json::Value) -> u64 { T!(Numbered(Param, "k", 0)) }"#,
	);

	assert!(
		Has(
			&Numbered,
			".and_then(::serde_json::Value::as_u64).unwrap_or(0)"
		),
		"{Numbered}"
	);

	let Flagged = Expand_Only(
		r#"fn f(Param:&serde_json::Value) -> bool { T!(Flagged(Param, "k", false)) }"#,
	);

	assert!(
		Has(
			&Flagged,
			".and_then(::serde_json::Value::as_bool).unwrap_or(false)"
		),
		"{Flagged}"
	);

	let Valued = Expand_Only(
		r#"fn f(Param:&serde_json::Value) -> serde_json::Value { T!(Valued(Param, "k")) }"#,
	);

	assert!(
		Has(
			&Valued,
			".cloned().unwrap_or(::serde_json::Value::Null)"
		),
		"{Valued}"
	);

	let Child = Expand_Only(
		r#"fn f(Entry:&serde_json::Value) -> &str { T!(Entry |> Key("files") |> Child("icon") |> Texted |> Or("")) }"#,
	);

	assert!(
		Has(
			&Child,
			".get(\"files\").and_then(|Each| Each.get(\"icon\"))"
		),
		"{Child}"
	);

	let First = Expand_Only(
		r#"fn f(Items:&[serde_json::Value]) -> String { T!(Items |> First |> Texted |> Or("") |> Genic) }"#,
	);

	assert!(
		Has(
			&First,
			".first().and_then(::serde_json::Value::as_str).unwrap_or(\"\").to_string()"
		),
		"{First}"
	);

	let OrElse = Expand_Only(
		r#"fn f(Object:&serde_json::Map<String, serde_json::Value>) -> Option<&str> { T!(Object |> Key("providerModule") |> Or_Else(|| Object.get("provider")) |> Texted) }"#,
	);

	assert!(
		Has(
			&OrElse,
			".get(\"providerModule\").or_else(|| Object.get(\"provider\")).and_then(::serde_json::Value::as_str)"
		),
		"{OrElse}"
	);

	let Cloned = Expand_Only(
		r#"fn f(Entry:&serde_json::Value) -> Option<Vec<serde_json::Value>> { T!(Entry |> Key("categories") |> Listed |> Clone |> Default) }"#,
	);

	assert!(
		Has(
			&Cloned,
			".get(\"categories\").and_then(::serde_json::Value::as_array).cloned().unwrap_or_default()"
		),
		"{Cloned}"
	);

	let Texted_List = Expand_Only(
		r#"fn f(Items:&[i32]) -> Vec<String> { T!(Texted_List(Items)) }"#,
	);

	assert!(
		Has(&Texted_List, ".iter().map(|Each| Each.to_string()).collect()"),
		"{Texted_List}"
	);
}

use crate::Support::{Expand_Only::Fn as Expand_Only, Has::Fn as Has};
