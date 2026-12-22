//! # Hosted::URL::QueryEncode: percent-encoding for a query value
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: percent-encodes a query value, keeping ASCII
//!   alphanumerics, `-`, `_`, `.` and `~`, using `+` for spaces and uppercase
//!   hex escapes.
//! - `MUST` encode UTF-8 bytes one at a time as `%XX` uppercase (mechanism:
//!   `write!` with `:02X`).
//!
//! ## Limits
//!
//! - Encodes bytes, not characters: a multi-byte character becomes one `%XX`
//!   per byte.
//! - Does not decode.

use std::fmt::Write as _;

/// Percent-encodes a query value, using `+` for spaces.
pub fn Fn(Text:&str) -> String {

	let mut Out = String::with_capacity(Text.len());

	for Byte in Text.bytes() {
		match Byte {
			b'A'..=b'Z'
			| b'a'..=b'z'
			| b'0'..=b'9'
			| b'-'
			| b'_'
			| b'.'
			| b'~' => {
				Out.push(Byte as char);
			},

			b' ' => Out.push('+'),

			_ => {
				let _ = write!(Out, "%{Byte:02X}");
			},
		}
	}

	Out
}
