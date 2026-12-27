//! # Syntactic::TypeScript::Emit::Regex: escape a value for a regex pattern
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: prefixes every regular-expression metacharacter
//!   (`\ ^ $ . | ? * + ( ) [ ] { } /`) with `\` so the value matches literally
//!   inside a JavaScript regular-expression literal.
//! - `MUST` leave every other character unchanged.
//!
//! ## Limits
//!
//! - Pattern body only: it adds no `/.../flags` delimiters and does not
//!   validate regex syntax; `-`, `,`, `:` and `=` outside character classes are
//!   intentionally not escaped.

/// Escape a value for the body of a regular-expression literal.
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
