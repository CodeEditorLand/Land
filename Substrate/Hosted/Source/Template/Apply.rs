//! # Hosted::Template::Apply: placeholder substitution
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Params>) -> String`: replaces every placeholder token with
//!   its value, in the order given; an unknown placeholder is left untouched.
//! - `MUST` apply the pairs in the order given (mechanism: the `for` loop over
//!   `Params`).
//!
//! ## Limits
//!
//! - Pure string substitution: no escaping, parsing or validation is
//!   performed.
//! - A later pair can rewrite text an earlier pair inserted.

/// Replaces every placeholder token with its value.
pub fn Fn(Text:&str, Params:&[(&str, &str)]) -> String {
	let mut Out = Text.to_string();

	for (Name, Value) in Params {
		Out = Out.replace(Name, Value);
	}

	Out
}
