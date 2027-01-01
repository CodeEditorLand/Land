//! # LibraryStore::Foundation::Family::Codec: canonical typed binary family row encoding
//!
//! ## Contract
//! - `Encode(<Key>, <Row>) -> Result<Vec<u8>, String>` MUST encode one family
//!   row through `Tabular::Record::Codec` (`LTF1`), never JSON text: the row is
//!   projected to canonical typed slots (`Row { Key, Slots }`) and encoded
//!   binary.
//! - `Decode(<Bytes>) -> Result<T, String>` MUST decode `LTF1` rows through
//!   `Tabular::Record::Codec`; legacy JSON bytes written before the typed codec
//!   (not starting with the `LTF1` magic) stay readable until the table is
//!   republished with the typed codec.
//! - JSON values are used only as the in-memory bridge between the derived
//!   serde row shape and canonical typed slots; no JSON text is stored.
//!
//! ## Limits
//! - One row per value; the key is carried as the typed row identity.

/// Project one family row to its canonical typed slot row (no encoding yet).
pub fn Project<T: Serialize>(
	Key: &str,

	Row: &T,
) -> Result<Tabular::Record::Codec::Row, String> {
	let Value =
		serde_json::to_value(Row).map_err(|Problem| Problem.to_string())?;

	Tabular::Record::Codec::From_Value(Key, &Value)
}

/// Encode one family row as a canonical typed binary `LTF1` value.
pub fn Encode<T: Serialize>(Key: &str, Row: &T) -> Result<Vec<u8>, String> {
	Tabular::Record::Codec::Encode(&Project(Key, Row)?)
}

/// Decode one family row from canonical typed binary `LTF1` bytes (or legacy
/// JSON bytes).
pub fn Decode<T: DeserializeOwned>(Bytes: &[u8]) -> Result<T, String> {
	let Value = if Bytes.starts_with(b"LTF1") {
		Tabular::Record::Codec::To_Value(&Tabular::Record::Codec::Decode(
			Bytes,
		)?)
	} else {
		serde_json::from_slice::<serde_json::Value>(Bytes)
			.map_err(|Problem| Problem.to_string())?
	};

	serde_json::from_value::<T>(Value).map_err(|Problem| Problem.to_string())
}

use super::*;
