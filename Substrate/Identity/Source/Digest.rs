//! # Identity::Digest: a digest that cannot hold a non-digest
//!
//! ## Contract
//!
//! - `IdentityDigest`: a SHA-256 digest spelled as exactly 64 lowercase
//!   hexadecimal characters.
//! - `Type::Fn(&[u8]) -> Type`: hash the bytes through the shared
//!   `Hosted::Digest::Bytes::Fn` (SHA-256, lowercase hexadecimal).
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
//!
//! Schema index: this file holds `Digest::IdentityDigest` and declares its
//! children.

pub mod Fn;

pub mod ImplDeserialize;

pub mod ImplDisplay;

pub mod ImplSerialize;

pub mod Parse;

pub mod Text;

mod Width;

/// A SHA-256 digest, spelled the one way this context spells one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdentityDigest(String);

// Carrier subject Kind for one identity digest row.
Carrier::Define_Container_Kind!(DigestKind, "IdentityDigest", IdentityDigest);

/// Canonical Container row carrying one identity digest row as its Body.
pub type DigestContainer = Carrier::Container<DigestKind>;

/// Canonical Item-role alias for one identity digest row Container row.
pub type DigestNotice = Carrier::Notice<DigestKind>;

impl IdentityDigest {
	/// Wraps one identity digest row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> DigestContainer {
		DigestContainer::From_Body(NoticeID.into(), self.clone())
	}
}
