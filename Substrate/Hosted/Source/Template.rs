//! # Hosted::Template: parameterised asset templates
//!
//! ## Contract
//!
//! - `Apply(<Text>, <Params>) -> String`: replaces every placeholder token
//!   with its value, in the order given; an unknown placeholder is left
//!   untouched.
//! - `Items(<Items>, <Indent>) -> String`: renders comma-terminated items one
//!   per line with a leading newline and trailing newline, each prefixed with
//!   `<Indent>`; empty input yields `""`.
//! - `Lines(<Items>, <Indent>) -> String`: renders items one per line, each
//!   prefixed with `<Indent>`, without a trailing newline; empty input yields
//!   `""`.
//!
//! ## Limits
//!
//! - Pure string substitution: no escaping, parsing or validation is performed.
//! - Placeholders are exact tokens supplied by the caller (for example
//!   `__ROWS__`), so a template author keeps them syntactically valid
//!   TypeScript (an identifier in an expression slot, or text inside a
//!   comment).

/// Replaces every placeholder token with its value.
pub fn Apply(Text:&str, Params:&[(&str, &str)]) -> String {
	let mut Out = Text.to_string();

	for (Name, Value) in Params {
		Out = Out.replace(Name, Value);
	}

	Out
}

/// Renders comma-terminated items one per line with a leading and trailing
/// newline.
pub fn Items(Items:&[String], Indent:&str) -> String {
	if Items.is_empty() {
		return String::new();
	}

	let Body:Vec<String> = Items
		.iter()
		.map(|Item| format!("{Indent}{Item},\n"))
		.collect();

	format!("\n{}", Body.concat())
}

/// Renders items one per line without a trailing newline.
pub fn Lines(Items:&[String], Indent:&str) -> String {
	Items
		.iter()
		.map(|Item| format!("{Indent}{Item}"))
		.collect::<Vec<_>>()
		.join("\n")
}
