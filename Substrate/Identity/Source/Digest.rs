//! # Identity::Digest: a digest that cannot hold a non-digest
//!
//! ## Contract
//!
//! - `Type`: a SHA-256 digest spelled as exactly 64 lowercase hexadecimal
//!   characters.
//! - `Type::Fn(&[u8]) -> Type`: hash the bytes with SHA-256 and encode them
//!   through `Hex::Fn`.
//! - `Type::Parse(&str) -> Option<Type>`: accept exactly 64 lowercase
//!   hexadecimal characters, otherwise `None`.
//! - `Type::Text(&self) -> &str`: the 64 characters.
//! - `MUST` accept only 64 lowercase hexadecimal characters (mechanism: `Parse`
//!   length and byte-range check; private field).
//! - Refuses a non-digest on deserialisation (mechanism: `Result` with
//!   `serde::de::Error::custom`).
//!
//! ## Limits
//!
//! - Does not accept uppercase, a `sha256:` prefix or any other length.
//! - Does not hash a digest twice; `Parse` reads text and `Fn` hashes bytes.
//! - Does not truncate; a caller projects from `Text`.
//!
//! Because: a `String` field let an empty string or a sentence sit where a
//! digest belongs, moving the check from every reader to one constructor.
//!
//! Implementation detail: `Width` is used by `Parse` alone.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::Digest as _;

/// The number of lowercase hexadecimal characters a SHA-256 digest has.
const Width:usize = 64;

/// A SHA-256 digest, spelled the one way this context spells one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Type(String);

impl Type {
	/// The digest of these bytes: SHA-256, lowercase hexadecimal.
	pub fn Fn(Bytes:&[u8]) -> Type {
		Type(super::Hex::Fn(sha2::Sha256::digest(Bytes).as_slice()))
	}

	/// The digest this text states, or none when it is not one.
	pub fn Parse(Text:&str) -> Option<Type> {
		let Bytes = Text.as_bytes();

		let IsDigest = Bytes.len() == Width
			&& Bytes
				.iter()
				.all(|Each| matches!(Each, b'0'..=b'9' | b'a'..=b'f'));

		match IsDigest {
			true => Some(Type(Text.to_string())),

			false => None,
		}
	}

	/// The 64 lowercase hexadecimal characters.
	pub fn Text(&self) -> &str { &self.0 }
}

impl std::fmt::Display for Type {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.0)
	}
}

impl Serialize for Type {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_str(&self.0)
	}
}

impl<'De> Deserialize<'De> for Type {
	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Type, Each::Error> {
		let Text = String::deserialize(Deserializer)?;

		match Type::Parse(&Text) {
			Some(Each) => Ok(Each),

			None => {
				Err(serde::de::Error::custom(format!(
					"{Text:?} is not 64 lowercase hexadecimal characters"
				)))
			},
		}
	}
}
