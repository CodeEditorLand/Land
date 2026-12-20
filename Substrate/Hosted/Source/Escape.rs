//! # Hosted::Escape: canonical text escaping
//!
//! ## Contract
//!
//! - `HTML(<Text>) -> String`: escapes `&`, `<`, `>` and `"` as HTML entities.
//! - `Rust(<Text>) -> String`: escapes `"`, `\`, newline, carriage return, tab
//!   and control characters below `0x20` as `\uXXXX`; other characters pass
//!   through unchanged.
//!
//! ## Limits
//!
//! - `HTML` does not escape `'`.
//! - `Rust` escapes the body of a Rust string literal only: it adds no quotes
//!   and leaves non-ASCII line separators unchanged.

use std::fmt::Write as _;

/// Escapes HTML special characters in text.
pub fn HTML(Text:&str) -> String {

	Text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}

/// Escapes `Text` into the body of a Rust string literal.
pub fn Rust(Text:&str) -> String {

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
