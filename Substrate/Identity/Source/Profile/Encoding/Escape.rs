//! # Identity::Profile::Encoding::Escape: escape one string
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Value>)`: one string, escaped the way the sorted contract
//!   escapes one.
//!
//! ## Limits
//!
//! - Escapes quotes, backslashes and control characters, but not non-ASCII
//!   characters.

/// One string, escaped the way the sorted contract escapes one.
pub(super) fn Fn(Out: &mut String, Value: &str) {
	Out.push('"');

	for Each in Value.chars() {
		match Each {
			'"' => Out.push_str("\\\""),

			'\\' => Out.push_str("\\\\"),

			'\u{08}' => Out.push_str("\\b"),

			'\u{0C}' => Out.push_str("\\f"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Each if (Each as u32) < 0x20 => {
				Out.push_str(&format!("\\u{:04x}", Each as u32));
			},

			Each => Out.push(Each),
		}
	}

	Out.push('"');
}
