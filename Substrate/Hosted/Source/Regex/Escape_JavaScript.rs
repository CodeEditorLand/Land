//! # Hosted::Regex::Escape_JavaScript: quote literal text for a JavaScript regex literal
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: prefixes every regular-expression metacharacter
//!   (`\ ^ $ . | ? * + ( ) [ ] { } /`) with `\` so the value matches literally
//!   inside a JavaScript/TypeScript regular-expression literal; every other
//!   character passes through unchanged.
//! - `MUST` round-trip: the escaped body matches `<Text>` literally.
//!
//! ## Limits
//!
//! - Pattern body only: it adds no `/.../flags` delimiters and does not
//!   validate regex syntax; `-`, `,`, `:` and `=` outside character classes are
//!   intentionally not escaped.
//! - JavaScript regex literals additionally escape `/`; Rust regexes use
//!   `Hosted::Regex::Escape::Fn` instead.

/// Escapes a value for the body of a JavaScript regular-expression literal.
pub fn Fn(Value:&str) -> String {

	let mut Out = String::with_capacity(Value.len());

	for Character in Value.chars() {
		match Character {
			'\\' | '^' | '$' | '.' | '|' | '?' | '*' | '+' | '(' | ')'
			| '[' | ']' | '{' | '}' | '/' => {
				Out.push('\\');

				Out.push(Character);
			},

			Each => Out.push(Each),
		}
	}

	Out
}
