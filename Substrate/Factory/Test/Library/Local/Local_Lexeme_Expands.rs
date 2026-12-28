//! # Factory::Test::Library::Local::Local_Lexeme_Expands: local lexeme expansion
//!
//! ## Contract
//!
//! - A compiled local `V!` lexeme expands `Alias_Text` to its method chain and
//!   removes the `V!` call.

#[test]
fn Fn() {

	let Local = Factory::Local::Compile::Fn(
		r#"
use Lexeme::L;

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
"#,
	)
	.expect("local lexemes");

	let Out = Expand::Entry::Fn(
		r#"use crate::{Runtime::Host, Template::V, dev_log};

fn f(Parameter:&serde_json::Value) -> &str {
	V!(Alias_Text(Parameter, "channel", "name", "?"))
}
"#,
		&Local,

		"test.rs",
	)
	.expect("expansion");

	assert!(!Out.contains("V!("), "{Out}");

	assert!(
		Has(
			&Out,

			"(Parameter).get(\"channel\").or_else(|| \
			 (Parameter).get(\"name\")).and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"?\")"
		),

		"{Out}"
	);
}

use Factory::Expand;

use crate::Support::Has::Fn as Has;
