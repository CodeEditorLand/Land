//! # Hosted::Code::Literal: quoted Rust and TypeScript string literals
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: returns one double-quoted Rust string literal
//!   whose body is escaped through `Hosted::Escape::Rust::Fn` (quotes,
//!   backslashes, newline, CR, tab and every control character below 0x20).
//! - `TypeScript_Fn(<Text>) -> String`: returns one double-quoted TypeScript
//!   string literal escaping quotes, backslashes, newline, CR and tab. It is
//!   the canonical quoted literal for Hosted source emitters; `Syntactic` sits
//!   above Hosted and its OXC-backed `TypeScript::Emit::String::Fn` owns the
//!   parser/AST path with the same quoted-string contract.
//! - `MUST` route every first-party Rust string literal through this leaf or
//!   `Hosted::Escape::Rust::Fn`; no local Rust or TypeScript escaper is added
//!   beside it.
//!
//! ## Limits
//!
//! - String literals only; byte strings, raw strings and character literals are
//!   not produced.
//! - `TypeScript_Fn` escapes the common JSON-compatible characters only;
//!   template-literal quasis keep their own escaping owner.

/// Quote and escape one Rust string literal.
pub fn Fn(Text: &str) -> String {
	format!("\"{}\"", crate::Escape::Rust::Fn(Text))
}

/// Quote and escape one TypeScript string literal.
pub fn TypeScript_Fn(Text: &str) -> String {
	let mut Out = String::with_capacity(Text.len() + 2);

	Out.push('"');

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}
