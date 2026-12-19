//! # Hosted::Hex: lowercase hex encoding
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: encodes bytes as lowercase hexadecimal, two
//!   characters per byte.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Encoding only: callers hash with `sha2` and pass the digest bytes here.

/// Lower-case hex encoding of bytes.
pub fn Fn(Bytes:&[u8]) -> String {
	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Byte in Bytes {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}
