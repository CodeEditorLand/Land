//! # LibraryStore::Runtime::Ask::Row

/// Read every published artefact from an already-open read transaction.
///
/// The one parse of the artefact table: `Ask::Fn` and `Snapshot::Load` both
/// call it, so a record cannot mean two things to two readers.
pub fn Fn(Read:&redb::ReadTransaction) -> Result<Vec<Published>, String> {

	// An absent table and an empty table are the same answer: nothing
	// published, which `Row::Bytes` already answers with an empty list.
	let Row = Tabular::Storage::Row::Bytes::Fn(
		Read,

		Table::Structure::Record::Artefact::Const,
	)?;

	let mut Out:Vec<Published> =
		Tabular::Storage::Row::Parse::Fn(Row, |Key, Bytes| {
			let Text = S!(Try(std::str::from_utf8(Bytes)))?.to_string();

			let Value:serde_json::Value = S!(Try(serde_json::from_str(&Text)))?;

			let Field = |Name:&str| -> String { S!(Owned(Value, Name, "")) };

			// A record whose schema major this build does not know is refused
			// by name: its digest may have been computed under a different
			// definition, and two incomparable identities silently mixed is the
			// defect the schema id prevents.
			let Schema = Field("Schema");

			if Schema != crate::Runtime::Publish::SCHEMA::Const {
				return Err(format!(
					"artefact `{}` carries schema `{}`, this build writes `{}`",

					Key,

					Schema,

					crate::Runtime::Publish::SCHEMA::Const
				));
			}

			let Element = Field("Element");

			if Element.is_empty() {
				return Err(format!(
					"artefact `{}` does not name its element",

					Key
				));
			}

			Ok(Published {
				At:Field("At"),

				Digest:Field("Digest"),

				Element,

				Kind:Field("Kind"),

				Variant:Field("Variant"),
			})
		})?;

	Out.sort_by(|A, B| (&A.Element, &A.Kind).cmp(&(&B.Element, &B.Kind)));

	Ok(Out)
}

use super::*;
