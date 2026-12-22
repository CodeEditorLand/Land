//! # Hosted::Test::Template: parameterised asset templates
//!
//! ## Contract
//!
//! - `Template::Apply::Fn(<Text>, <Params>)` MUST replace every supplied
//!   placeholder token with its value and leave unknown tokens untouched.
//! - `Template::Items::Fn(<Items>, <Indent>)` MUST render comma-terminated
//!   lines with a leading and trailing newline, and `""` when empty.
//! - `Template::Lines::Fn(<Items>, <Indent>)` MUST render lines without a
//!   trailing newline, and `""` when empty.
//!
//! ## Limits
//!
//! - Pure string substitution; no escaping or parsing.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Template;

#[test]
fn Template_Replaces_And_Renders_Items() {

	assert_eq!(
		Template::Apply::Fn(
			"// source __SOURCE__\nconst Rows = [/* __ROWS__ */];",

			&[("__SOURCE__", "a.rs"), ("__ROWS__", "x")],
		),

		"// source a.rs\nconst Rows = [/* x */];"
	);

	assert_eq!(
		Template::Apply::Fn("__UNKNOWN__", &[("__KNOWN__", "x")]),

		"__UNKNOWN__"
	);

	assert_eq!(Template::Items::Fn(&[], "\t"), "");

	assert_eq!(
		Template::Items::Fn(&["a".to_string(), "b".to_string()], "\t"),

		"\n\ta,\n\tb,\n"
	);

	assert_eq!(Template::Lines::Fn(&[], "\t"), "");

	assert_eq!(
		Template::Lines::Fn(&["a".to_string(), "b".to_string()], "\t"),

		"\ta\n\tb"
	);
}
