//! # Hosted::Hex::Decode: decode hexadecimal text into bytes
//!
//! ## Contract
//!
//! - `Fn(<Content>) -> Result<Vec<u8>, String>`: ignores whitespace, accepts
//!   upper- and lower-case ASCII hex digits in pairs, and returns the decoded
//!   bytes.
//! - `Strict::Fn(<Content>) -> Result<Vec<u8>, String>`: the same decoding
//!   without the whitespace tolerance; any non-hex character is refused.
//! - Refuses an odd number of digits as `hex content has an odd number of
//!   digits`, and a non-hex character as `invalid hex digit '<char>'`
//!   (mechanism: `Result`).
//! - `MUST` never panic on any input, including empty text.
//!
//! ## Limits
//!
//! - The error text carries no caller prefix; a caller with a product error
//!   prefix adds it when mapping the error.
//! - Whitespace is skipped everywhere, so `48 65` and `4865` decode alike.

pub mod Strict;

/// Decode hexadecimal text into bytes, ignoring whitespace.
///
/// # Errors
///
/// Returns an error message when the number of digits is odd or a digit is
/// not hexadecimal.
pub fn Fn(Content: &str) -> Result<Vec<u8>, String> {
	let Digits: Vec<char> = Content
		.chars()
		.filter(|Character| !Character.is_whitespace())
		.collect();

	if Digits.len() % 2 != 0 {
		return Err("hex content has an odd number of digits".to_string());
	}

	let mut Out = Vec::with_capacity(Digits.len() / 2);

	for Pair in Digits.chunks_exact(2) {
		let High = Pair[0]
			.to_digit(16)
			.ok_or_else(|| format!("invalid hex digit '{}'", Pair[0]))?;

		let Low = Pair[1]
			.to_digit(16)
			.ok_or_else(|| format!("invalid hex digit '{}'", Pair[1]))?;

		Out.push(((High << 4) | Low) as u8);
	}

	Ok(Out)
}
