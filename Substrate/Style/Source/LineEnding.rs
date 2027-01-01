//! # Style::LineEnding: normalise a text's endings and last newline
//!
//! ## Contract
//!
//! - `Normalise(Text:&str) -> String`: replace `\r\n` with `\n` and append a
//!   final `\n` when missing.
//! - `MUST` leave a text already ending its lines with `\n` untouched
//!   (mechanism: `Converted == Text`).
//!
//! ## Limits
//!
//! - Does not strip a byte-order mark; the text keeps it.
//! - Does not convert a lone `\r`; only the `\r\n` pair is replaced.
//!
//! Because: both `dum Format` and the emitters must end a generated file the
//! same way, so the rule lives below both.

/// The text with its lines and its last line ended by `\n`.
pub fn Normalise(Text: &str) -> String {

	let Converted = Text.replace("\r\n", "\n");

	if Converted.is_empty() || Converted.ends_with('\n') {
		return Converted;
	}

	let mut Done = Converted;

	Done.push('\n');

	Done
}
