//! # Style::Keys::Collect::Literal_Key: the key text of a string literal
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Option<String>` MUST return the key text of a string
//!   literal token, without its quotes.
//!
//! ## Limits
//!
//! - Accepts a leading `r`/`#` prefix only.

/// The key text of a string literal token, without its quotes.
pub fn Fn(Text:&str) -> Option<String> {

	let Trimmed = Text.trim_start_matches(['r', '#']);

	let Inner = Trimmed.strip_prefix('"')?.strip_suffix('"')?;

	Some(Inner.to_string())
}
