//! # Hosted::Escape::Rust: Rust string-literal body escaping
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes `"`, `\`, newline, carriage return, tab
//!   and control characters below `0x20` as `\uXXXX`; other characters pass
//!   through unchanged.
//! - `MUST` escape every control character below `0x20` (mechanism: the `Each
//!   if (Each as u32) < 0x20` arm).
//!
//! ## Limits
//!
//! - Escapes the body of a Rust string literal only: it adds no quotes and
//!   leaves non-ASCII line separators unchanged.
//! - Hex escapes are lowercase (`\u000b`).

use std::fmt::Write as _;

/// Escapes `Text` into the body of a Rust string literal.
pub fn Fn(Text:&str) -> String {

	let mut Out = String::with_capacity(Text.len());

	for Each in Text.chars() {
		match Each {
			'"' => Out.push_str("\\\""),

			'\\' => Out.push_str("\\\\"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Each if (Each as u32) < 0x20 => {
				let _ = write!(Out, "\\u{:04x}", Each as u32);
			},

			Each => Out.push(Each),
		}
	}

	Out
}
