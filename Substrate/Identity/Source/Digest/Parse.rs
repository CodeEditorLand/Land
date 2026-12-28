//! # Identity::Digest::Parse: read a digest from text
//!
//! ## Contract
//!
//! - `Type::Parse(&str) -> Option<Type>`: accept exactly 64 lowercase
//!   hexadecimal characters, otherwise `None`.
//! - `MUST` accept only 64 lowercase hexadecimal characters (mechanism: `Parse`
//!   length and byte-range check; private field).
//!
//! ## Limits
//!
//! - Does not accept uppercase, a `sha256:` prefix or any other length.

impl Type {

	/// The digest this text states, or none when it is not one.
	pub fn Parse(Text:&str) -> Option<Type> {
		let Bytes = Text.as_bytes();

		match Bytes.len() == super::Width::Const
			&& Bytes
				.iter()
				.all(|Each| matches!(Each, b'0'..=b'9' | b'a'..=b'f'))

		{
			true => Some(Type(Text.to_string())),

			false => None,
		}
	}
}

use super::Type;
