//! # Factory::Test::Library::Pipe::Then_Pipe_Form_Expands: `Then` form
//!
//! ## Contract
//!
//! - `Param Then Key("value") Then Texted Then Or("")` expands to the method
//!   chain.

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;

#[test]
fn Fn() {
	let Out = Expand_Only(
		r#"fn f(Param:&serde_json::Value) {
	let _ = T!(Param Then Key("value") Then Texted Then Or(""));
}
"#,
	);

	assert!(
		Has(
			&Out,
			"(Param).get(\"value\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);
}
