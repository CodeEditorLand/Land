//! # LibraryStore::Foundation::Family::Stored_Digest: the digest recorded for a family in `Metadata/<Family>/digest`, if any, from the active transaction, the read scope or a read-only snapshot

/// The digest recorded for a family in `Metadata/<Family>/digest`, if any,
/// from the active transaction, the active read scope or a read-only snapshot.
pub fn Fn(Store: &Path, Name: &str) -> Result<Option<String>, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Some(Write) = Borrow.as_ref() else {
				return Err(String::from("active transaction unavailable"));
			};

			let Meta = Compositional::Recover! {
				Result: Write.open_table(Tabular::Storage::Table::Foundation::Identity::Metadata::Const),

				Miss: return Ok(None),
			};

			Of(&Meta, Name)
		});
	}

	Snapshot::With_Read(Store, |Read| {
		let Meta = Compositional::Recover! {
			Result: Read.open_table(Tabular::Storage::Table::Foundation::Identity::Metadata::Const),

			Miss: return Ok(None),
		};

		Of(&Meta, Name)
	})
}

/// Read `Metadata/<Name>/digest` from an already-open Metadata table.
pub(super) fn Of<T: ReadableTable<&'static str, &'static [u8]>>(
	Meta: &T,

	Name: &str,
) -> Result<Option<String>, String> {
	let Key = format!("Metadata/{Name}/digest");

	let Found: Option<Vec<u8>> = match S!(Try(Meta.get(Key.as_str())))? {
		Some(Value) => Some(Value.value().to_vec()),

		None => None,
	};

	match Found {
		Some(Bytes) => {
			let JSON: serde_json::Value =
				S!(Try(crate::Foundation::Metadata::Decode(&Bytes)))?;

			Ok(S!(JSON.get("Digest") |> Texted |> Map(|Each| Each.to_string())))
		},

		None => Ok(None),
	}
}

use super::*;
