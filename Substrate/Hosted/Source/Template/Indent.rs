//! # Hosted::Template::Indent: prefix every non-empty line
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Prefix>) -> String`: prefixes each non-empty line of `<Text>`
//!   with `<Prefix>`, keeping empty lines empty and preserving a trailing
//!   newline. An empty prefix or empty text returns the input.
//! - `MUST` never add or remove newline characters.
//!
//! ## Limits
//!
//! - Lines are split on `\n` only; a trailing `\r` stays part of its line.
//! - No trimming, reflow or tab expansion.

/// Prefixes every non-empty line of `Text` with `Prefix`.
pub fn Fn(Text: &str, Prefix: &str) -> String {
	if Text.is_empty() || Prefix.is_empty() {
		return Text.to_string();
	}

	let mut Out = String::with_capacity(Text.len() + Prefix.len() * 4);

	for (Index, Line) in Text.split('\n').enumerate() {
		if Index > 0 {
			Out.push('\n');
		}

		if !Line.is_empty() {
			Out.push_str(Prefix);
		}

		Out.push_str(Line);
	}

	Out
}
