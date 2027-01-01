//! # Hosted::Text::ReplaceCaseInsensitive: case-insensitive replacement
//!
//! ## Contract
//!
//! - `Fn(<Text>, <From>, <To>) -> String`: replaces every case-insensitive
//!   occurrence of `<From>` with `<To>`.
//! - `MUST` return the text unchanged when `<From>` is empty (mechanism: the
//!   early return).
//!
//! ## Limits
//!
//! - ASCII case folding only (`to_ascii_lowercase`), so non-ASCII case pairs do
//!   not match.
//! - Matching is by byte offset on the lowercased copy; the output is built
//!   from the original text character by character.

/// Replaces every case-insensitive occurrence of `From` with `To`.
pub fn Fn(Text: &str, From: &str, To: &str) -> String {
	if From.is_empty() {
		return Text.to_string();
	}

	let Lower = Text.to_ascii_lowercase();

	let Needle = From.to_ascii_lowercase();

	let mut Out = super::Builder::TextBuilderRow::New();

	let mut At = 0usize;

	while At < Text.len() {
		if Lower[At..].starts_with(&Needle) {
			Out.Text(To);

			At += From.len();

			continue;
		}

		let Each = Text[At..].chars().next().unwrap_or('\0');

		Out.Char(Each);

		At += Each.len_utf8();
	}

	Out.Finish()
}
