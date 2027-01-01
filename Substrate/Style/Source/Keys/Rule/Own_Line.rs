//! # Style::Keys::Rule::Own_Line: whether a comment owns its line
//!
//! ## Contract
//!
//! - `Fn(Source:&str, At:usize) -> bool` MUST report whether only whitespace
//!   precedes a comment on its line.
//!
//! ## Limits
//!
//! - Scans back to the preceding newline only.

/// Whether only whitespace precedes a comment on its line.
pub fn Fn(Source: &str, At: usize) -> bool {
	let Head = Source.get(..At).unwrap_or("");

	match Head.rfind('\n') {
		Some(Index) => Head[Index + 1..].trim().is_empty(),

		None => Head.trim().is_empty(),
	}
}
