//! # Hosted::Markdown::Block::FenceBody: a `.md` asset's fenced body
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: strips a leading fenced code block opening line
//!   and trailing closing fence from a `.md` asset, preserving one trailing
//!   newline; unfenced text is returned trimmed with one newline.
//! - `MUST` return an empty string for an empty body (mechanism: early return).
//!
//! ## Limits
//!
//! - Recognises only a leading ```` ``` ```` line and a trailing ```` ``` ````
//!   fence; it does not validate the language tag.
//! - Does not unescape the body.

/// Strips a leading fenced code block opening line and trailing closing fence,
/// preserving one trailing newline; unfenced text is trimmed with one newline.
pub fn Fn(Text:&str) -> String {
	let Trimmed = Text.trim_start_matches('\n');

	let Body = match Trimmed.strip_prefix("```") {
		Some(Rest) => Rest.split_once('\n').map(|(_, Body)| Body).unwrap_or(""),

		None => Trimmed,
	};

	let Body = Body.trim_end();

	let Body = Body.strip_suffix("```").unwrap_or(Body).trim_end();

	if Body.is_empty() {
		return String::new();
	}

	format!("{Body}\n")
}
