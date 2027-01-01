//! # Hosted::Hex::Decode::Strict: decode strict hexadecimal text into bytes
//!
//! ## Contract
//!
//! - `Fn(<Content>) -> Result<Vec<u8>, String>`: accepts only ASCII hexadecimal
//!   digits in pairs (upper- or lower-case) and returns the decoded bytes.
//!   Unlike `super::Fn`, whitespace is not skipped.
//! - Refuses any non-hex character and an odd digit count without panicking.
//!
//! ## Limits
//!
//! - No `0x` prefix, separators or whitespace are accepted; callers that want
//!   whitespace-tolerant decoding use `super::Fn`.

/// Decode strict hexadecimal text into bytes.
///
/// # Errors
///
/// Returns an error message when a character is not hexadecimal or the digit
/// count is odd.
pub fn Fn(Content:&str) -> Result<Vec<u8>, String> {

	if let Some(Character) =
		Content.chars().find(|Each| !Each.is_ascii_hexdigit())

	{
		return Err(format!("invalid hex digit '{Character}'"));
	}

	super::Fn(Content)
}
