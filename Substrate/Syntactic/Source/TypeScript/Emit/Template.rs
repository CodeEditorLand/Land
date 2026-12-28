//! # Syntactic::TypeScript::Emit::Template: escape a value for a template quasi
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: escapes `\`, newline, carriage return, tab,
//!   U+2028, U+2029, `$` and backtick so the value can be spliced into a
//!   template-literal quasi without opening an expression or closing the
//!   literal.
//! - `MUST` leave every other character, including non-ASCII text, unchanged.
//!
//! ## Limits
//!
//! - Body only: it adds no surrounding backticks and does not escape `${...}`
//!   expressions, which are not part of a quasi.

/// Escape a value for the body of a template-literal quasi.
pub fn Fn(Value:&str) -> String {

	let mut Out = String::with_capacity(Value.len());

	for Character in Value.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			'\u{2028}' => Out.push_str("\\u2028"),

			'\u{2029}' => Out.push_str("\\u2029"),

			'$' => Out.push_str("\\$"),

			'`' => Out.push_str("\\`"),

			Each => Out.push(Each),
		}
	}

	Out
}
