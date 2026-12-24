//! # Factory::Test::Library::Shape::Named_Shape_Expands: named shape expansion
//!
//! ## Contract
//!
//! - `T!(Texted(Param, "commandId", ""))` expands to the named shape's method
//!   chain.

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;

#[test]
fn Fn() {
	let Out = Expand_Only(
		r#"//! doc
use Factory::T;

fn f(Param:&serde_json::Value) -> &str {
	T!(Texted(Param, "commandId", ""))
}
"#,
	);

	assert!(!Out.contains("T!("), "{Out}");

	assert!(
		Has(
			&Out,
			"(Param).get(\"commandId\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);
}
