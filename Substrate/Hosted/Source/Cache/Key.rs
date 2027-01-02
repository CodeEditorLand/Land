//! # Hosted::Cache::Key: namespaced typed cache key with producer and source digests
//!
//! ## Contract
//!
//! - `Of(Namespace, Name, Producer_Digest, Source_Digest) -> Result<Key,
//!   String>`: builds one validated key. `Namespace` is a safe directory
//!   identifier (lowercase ASCII letters, digits, `-`, `_`, `.`), `Name` is the
//!   logical cache slot (a relative path, pin or content hash) and both digests
//!   are non-empty producer and source identities.
//! - `Slot_Of(&self)`: SHA-256 of `Namespace` and `Name` only. It names the
//!   on-disk slot so a changed producer or source digest maps to the same slot
//!   and is reported as `Read::Stale` instead of silently hitting old bytes.
//! - `Digest_Of(&self)`: SHA-256 of the full identity (namespace, name,
//!   producer digest and source digest), recorded in the entry envelope.
//! - `Relative_Path(&self)`: `entries/<namespace>/<first two slot
//!   chars>/<slot>.entry`.
//! - `Matches(&self, Namespace, Name, Producer, Source)`: full identity
//!   equality.
//! - `Valid_Identifier(Value)`: whether a namespace or session identifier is a
//!   single safe path component.
//!
//! ## Limits
//!
//! - Keys are structural identities only; they do not hash input bytes. The
//!   caller supplies the source digest (for example a SHA-256 of inputs or a
//!   config digest).
//! - `Of` is the low-level primitive for tests and foreign keys; first-party
//!   cache keys are built through `Hosted::Cache::Address::Address::Key` and the
//!   typed `Hosted::Cache::Family` builders, which preserve every key byte.
//! - The slot hash is not a security boundary; the entry envelope is validated
//!   against the requested key on every read.

use std::path::PathBuf;

use sha2::{Digest, Sha256};

/// Whether `Value` is a single safe namespace or session path component.
pub fn Valid_Identifier(Value: &str) -> bool {
	!Value.is_empty()
		&& Value.len() <= 128
		&& Value.bytes().all(|Byte| {
			Byte.is_ascii_lowercase()
				|| Byte.is_ascii_digit()
				|| matches!(Byte, b'-' | b'_' | b'.')
		})
		&& Value != "."
		&& Value != ".."
}

/// One namespaced cache key carrying producer and source digests.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
	/// Cache namespace (directory component).
	pub Namespace: String,

	/// Logical slot name inside the namespace.
	pub Name: String,

	/// Digest identifying the producer (generator version, binary stamp).
	pub Producer: String,

	/// Digest identifying the producer inputs (source, config, pin).
	pub Source: String,
}

impl Key {
	/// Build a validated key; an empty or unsafe part is refused.
	pub fn Of(
		Namespace: &str,

		Name: &str,

		Producer_Digest: &str,

		Source_Digest: &str,
	) -> Result<Key, String> {
		if !Valid_Identifier(Namespace) {
			return Err(format!("invalid cache namespace: {Namespace:?}"));
		}

		for (Label, Value) in [
			("name", Name),
			("producer digest", Producer_Digest),
			("source digest", Source_Digest),
		] {
			if Value.is_empty() || Value.contains('\0') {
				return Err(format!("invalid cache {Label}: {Value:?}"));
			}
		}

		Ok(Key {
			Namespace: Namespace.to_string(),

			Name: Name.to_string(),

			Producer: Producer_Digest.to_string(),

			Source: Source_Digest.to_string(),
		})
	}

	/// The SHA-256 slot over `Namespace` and `Name` only.
	pub fn Slot_Of(&self) -> String { Self::Slot(&self.Namespace, &self.Name) }

	/// The slot hash for one namespace and name pair.
	pub fn Slot(Namespace: &str, Name: &str) -> String {
		let mut Hasher = Sha256::new();

		Hasher.update(b"land.cache-slot/1\0");

		Hasher.update(Namespace.as_bytes());

		Hasher.update(b"\0");

		Hasher.update(Name.as_bytes());

		crate::Hex::Fn(&Hasher.finalize())
	}

	/// The full identity digest recorded in the entry envelope.
	pub fn Digest_Of(&self) -> String {
		let mut Hasher = Sha256::new();

		for Part in [
			b"land.cache-key/1".as_slice(),
			self.Namespace.as_bytes(),
			self.Name.as_bytes(),
			self.Producer.as_bytes(),
			self.Source.as_bytes(),
		] {
			Hasher.update(Part);

			Hasher.update(b"\0");
		}

		crate::Hex::Fn(&Hasher.finalize())
	}

	/// The entry path relative to the cache root.
	pub fn Relative_Path(&self) -> PathBuf {
		let Slot = self.Slot_Of();

		PathBuf::from("entries")
			.join(&self.Namespace)
			.join(&Slot[..2])
			.join(format!("{Slot}.entry"))
	}

	/// Full identity equality against decoded entry fields.
	pub fn Matches(
		&self,

		Namespace: &str,

		Name: &str,

		Producer: &str,

		Source: &str,
	) -> bool {
		self.Namespace == Namespace
			&& self.Name == Name
			&& self.Producer == Producer
			&& self.Source == Source
	}
}
