//! # LibraryStore::Runtime::Ask::Row: parse one artefact record from its key and bytes

/// Parse one artefact record from its key and bytes.
///
/// The one parser of an artefact row: `Row::Parse_Rows`, `Row::Fn` and
/// `Row::One` all call it, so a record cannot mean two things to two readers.
pub fn Parse(Key: &str, Bytes: &[u8]) -> Result<Published, String> {
	let Value: serde_json::Value =
		S!(Try(crate::Foundation::Family::Codec::Decode(Bytes)))?;

	let Field = |Name: &str| -> String { S!(Owned(Value, Name, "")) };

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
		return Err(format!("artefact `{}` does not name its element", Key));
	}

	Ok(Published {
		At: Field("At"),

		Digest: Field("Digest"),

		Element,

		Kind: Field("Kind"),

		Variant: Field("Variant"),
	})
}

/// Parse every published artefact from its raw `(key, bytes)` rows.
///
/// The full-table read of the artefact table: `Ask::Fn` and `Snapshot::Load`
/// both call it, and every row is parsed by `Parse`.
pub fn Parse_Rows(
	Row: Vec<(String, Vec<u8>)>,
) -> Result<Vec<Published>, String> {
	let mut Out: Vec<Published> = Tabular::Storage::Row::Parse::Fn(Row, Parse)?;

	Out.sort_by(|A, B| (&A.Element, &A.Kind).cmp(&(&B.Element, &B.Kind)));

	Ok(Out)
}

/// Read every published artefact from an already-open read transaction.
pub fn Fn(Read: &redb::ReadTransaction) -> Result<Vec<Published>, String> {
	// An absent table and an empty table are the same answer: nothing
	// published, which `Row::Bytes` already answers with an empty list.
	Parse_Rows(Tabular::Storage::Row::Bytes::Fn(
		Read,
		Table::Structure::Record::Artefact::Const,
	)?)
}

/// Read one published artefact by element and kind from an already-open read
/// transaction: a direct `Table.get` on the keyed Artefact table.
///
/// An absent table and an absent key both answer `None`; only the asked row is
/// parsed by `Parse`, so a malformed row under another key is not read.
pub fn One(
	Read: &redb::ReadTransaction,

	Element: &str,

	Kind: &str,
) -> Result<Option<Published>, String> {
	let Opened =
		match Read.open_table(Table::Structure::Record::Artefact::Const) {
			Ok(Opened) => Opened,

			// Nothing has written this table yet, so it holds nothing.
			Err(redb::TableError::TableDoesNotExist(_)) => return Ok(None),

			Err(Problem) => return Err(format!("{Problem}")),
		};

	let Key = crate::Runtime::Publish::Key::Fn(Element, Kind);

	let Some(Bytes) = S!(Try(Opened.get(Key.as_str())))? else {
		return Ok(None);
	};

	Ok(Some(Parse(Key.as_str(), Bytes.value())?))
}

use redb::{ReadableDatabase, ReadableTable};

use super::*;
