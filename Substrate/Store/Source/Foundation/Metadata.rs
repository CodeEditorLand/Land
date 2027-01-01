//! # LibraryStore::Foundation::Metadata: canonical typed binary metadata rows
//!
//! ## Contract
//! - `Encode(<Key>, <Value>) -> Result<Vec<u8>, String>` MUST encode one
//!   metadata row (a JSON object of typed slots) through
//!   `Tabular::Record::Codec::Encode_Value` (`LTF1`), never JSON text.
//! - `Decode(<Bytes>) -> Result<serde_json::Value, String>` MUST decode `LTF1`
//!   metadata rows through `Tabular::Record::Codec::Decode_Value`; legacy JSON
//!   metadata bytes stay readable until the row is rewritten.
//! - The JSON value is only the in-memory bridge between the metadata shape and
//!   canonical typed slots; no JSON text is stored.
//!
//! ## Limits
//! - One metadata object per value; the key is carried as the typed row
//!   identity.

/// Encode one metadata row as canonical typed binary `LTF1` bytes.
pub fn Encode(Key: &str, Value: &serde_json::Value) -> Result<Vec<u8>, String> {
	Tabular::Record::Codec::Encode_Value(Key, Value)
}

/// Decode one metadata row from canonical typed binary `LTF1` bytes (or legacy
/// JSON bytes).
pub fn Decode(Bytes: &[u8]) -> Result<serde_json::Value, String> {
	Tabular::Record::Codec::Decode_Value(Bytes)
}
