//! # Hosted::Cache::Entry: one typed cache entry envelope
//!
//! ## Contract
//!
//! - `Schema` (`land.cache-entry/1`) is the only accepted envelope tag.
//! - `Struct` carries the key identity (`Namespace`, `Name`, `Producer`,
//!   `Source`), the optional owning `Session`, the `Updated` millisecond stamp
//!   and the typed JSON `Payload`.
//! - `New(Key, Session, Payload, Updated)`: builds an envelope for one key.
//! - `Encode`: serializes to UTF-8 JSON bytes.
//! - `Decode`: parses bytes and rejects a foreign schema or missing field as a
//!   corrupt record. `Decode_From`: the same validation while reading UTF-8
//!   JSON from a reader in bounded buffers (no raw-byte copy beside the decoded
//!   value).
//! - `Matches(Key)`: true only when every identity field equals the key.
//!
//! ## Limits
//!
//! - Structural validation only; the payload is deserialized into the caller's
//!   type by `Manager::Read`, and a type mismatch is reported as corrupt.

use serde::{Deserialize, Serialize};

use super::Key::Key;

/// Envelope schema tag shared by every managed cache entry.
pub const Schema: &str = "land.cache-entry/1";

/// One managed cache entry: identity, retention stamp and typed payload.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
	/// Envelope schema tag (`Schema`).
	pub Schema: String,

	/// Cache namespace.
	pub Namespace: String,

	/// Logical slot name.
	pub Name: String,

	/// Producer digest the payload was produced with.
	pub Producer: String,

	/// Source digest the payload was produced from.
	pub Source: String,

	/// Owning session when written under session retention.
	pub Session: Option<String>,

	/// Last write time in milliseconds since the UNIX epoch.
	pub Updated: u64,

	/// Typed payload value.
	pub Payload: serde_json::Value,
}

impl Entry {
	/// Build an envelope for `Key` at `Updated` milliseconds.
	pub fn New(
		Key: &Key,

		Session: Option<String>,

		Payload: serde_json::Value,

		Updated: u64,
	) -> Entry {
		Entry {
			Schema: Schema.to_string(),

			Namespace: Key.Namespace.clone(),

			Name: Key.Name.clone(),

			Producer: Key.Producer.clone(),

			Source: Key.Source.clone(),

			Session,

			Updated,

			Payload,
		}
	}

	/// Serialize the envelope to UTF-8 JSON bytes.
	pub fn Encode(&self) -> Result<Vec<u8>, String> {
		serde_json::to_vec(self)
			.map_err(|Cause| format!("encode cache entry: {Cause}"))
	}

	/// Decode bytes, rejecting a foreign schema or malformed envelope.
	pub fn Decode(Bytes: &[u8]) -> Result<Entry, String> {
		let Entry: Entry = serde_json::from_slice(Bytes)
			.map_err(|Cause| format!("decode cache entry: {Cause}"))?;

		Self::Validate(Entry)
	}

	/// Decode a UTF-8 JSON envelope from a reader, rejecting a foreign schema
	/// or malformed envelope; the reader is consumed in bounded buffers, so a
	/// large payload is never buffered as raw bytes beside the decoded value.
	pub fn Decode_From<Source: std::io::Read>(
		Source: Source,
	) -> Result<Entry, String> {
		let Entry: Entry = serde_json::from_reader(Source)
			.map_err(|Cause| format!("decode cache entry: {Cause}"))?;

		Self::Validate(Entry)
	}

	/// Reject a foreign schema.
	fn Validate(Entry: Entry) -> Result<Entry, String> {
		if Entry.Schema != Schema {
			return Err(format!(
				"foreign cache entry schema: {}",
				Entry.Schema
			));
		}

		Ok(Entry)
	}

	/// Whether every identity field equals `Key`.
	pub fn Matches(&self, Key: &Key) -> bool {
		Key.Matches(&self.Namespace, &self.Name, &self.Producer, &self.Source)
	}

	/// The validated key naming this envelope's identity.
	pub fn Key(&self) -> Result<Key, String> {
		Key::Of(&self.Namespace, &self.Name, &self.Producer, &self.Source)
	}
}
