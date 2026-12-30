//! # Hosted::Escape::Record: one-line backslash record codec
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: escapes `\` as `\\`, tab as `\t`, newline as `\n`
//!   and carriage return as `\r`; every other character passes through
//!   unchanged.
//! - `Unescape(<Value>) -> Option<String>`: reverses `Fn`; an unknown escape or
//!   a trailing lone `\` returns `None`.
//! - `MUST` round-trip every `&str`: `Unescape(&Fn(Value)) ==
//!   Some(Value.to_string())`.
//!
//! ## Limits
//!
//! - One record per line: the caller owns the field separator and line
//!   splitting. Other control characters are not escaped.

/// Escape a value onto one record line.
pub fn Fn(Value:&str) -> String {

	let mut Out = String::with_capacity(Value.len());

	for Ch in Value.chars() {
		match Ch {
			'\\' => Out.push_str("\\\\"),

			'\t' => Out.push_str("\\t"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			Other => Out.push(Other),
		}
	}

	Out
}

/// Reverse `Fn`; an unknown escape or trailing backslash returns `None`.
pub fn Unescape(Value:&str) -> Option<String> {

	let mut Out = String::with_capacity(Value.len());

	let mut Chars = Value.chars();

	while let Some(Ch) = Chars.next() {
		if Ch != '\\' {
			Out.push(Ch);

			continue;
		}

		match Chars.next()? {
			'\\' => Out.push('\\'),

			't' => Out.push('\t'),

			'n' => Out.push('\n'),

			'r' => Out.push('\r'),

			_ => return None,
		}
	}

	Some(Out)
}
