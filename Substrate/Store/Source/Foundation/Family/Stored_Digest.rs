//! # LibraryStore::Foundation::Family::Stored_Digest

/// The digest recorded for a family in `Metadata/<Family>/digest`, if any.
pub fn Fn(Store:&Path, Name:&str) -> Result<Option<String>, String> {

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Meta = Compositional::Recover! {
		Result: Read.open_table(Tabular::Storage::Table::Foundation::Identity::Metadata::Const),

		Miss: return Ok(None),
	};

	let Key = format!("Metadata/{Name}/digest");

	let Found:Option<Vec<u8>> = match S!(Try(Meta.get(Key.as_str())))? {
		Some(Value) => Some(Value.value().to_vec()),

		None => None,
	};

	match Found {
		Some(Bytes) => {
			let JSON:serde_json::Value =
				S!(Try(serde_json::from_slice(&Bytes)))?;

			Ok(S!(JSON.get("Digest") |> Texted |> Map(|Each| Each.to_string())))
		},

		None => Ok(None),
	}
}

use super::*;
