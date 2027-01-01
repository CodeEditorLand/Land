//! # Hosted::Markdown::Inline::InlineCode: inline code with a safe backtick fence
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: wraps text in a backtick delimiter longer than any
//!   run inside it.
//! - `MUST` pad with one space when the text starts or ends with a backtick
//!   (mechanism: the `starts_with`/`ends_with` check).
//!
//! ## Limits
//!
//! - The delimiter is `Longest + 1` backticks; the text is not otherwise
//!   modified.

/// Wraps text in a backtick delimiter longer than any backtick run inside it.
pub fn Fn(Text:&str) -> String {

	let mut Longest = 0usize;

	let mut Run = 0usize;

	for Each in Text.chars() {
		if Each == '`' {
			Run += 1;

			Longest = Longest.max(Run);
		} else {
			Run = 0;
		}
	}

	let Delimiter = "`".repeat(Longest + 1);

	let Pad = match Text.starts_with('`') || Text.ends_with('`') {
		true => " ",

		false => "",
	};

	[Delimiter.as_str(), Pad, Text, Pad, Delimiter.as_str()].concat()
}
