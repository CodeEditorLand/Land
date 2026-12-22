//! # LibraryStore::Ask: every artefact the store holds
//!
//! ## Contract
//!
//! - `Ask` MUST be the one reader of the artefact table; `Poll`, `Claim` and
//!   tools MUST ask it, never parse the table themselves.
//! - An absent store MUST be refused by name; a row that does not decode MUST
//!   be reported, never skipped.
//!
//! ## Limits
//!
//! - One parse, one shape; three readers over one table are three chances to
//!   disagree.
//! - No second artefact reader.

use std::path::Path;

use redb::ReadableDatabase;

use Tabular::Table;

use crate::Publish::Published;

/// Read every published artefact.
pub fn Fn(Store:&Path) -> Result<Vec<Published>, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	Row(&Read)
}

/// Read every published artefact from an already-open read transaction.
///
/// The one parse of the artefact table: `Ask::Fn` and `Snapshot::Load` both
/// call it, so a record cannot mean two things to two readers.
pub fn Row(Read:&redb::ReadTransaction) -> Result<Vec<Published>, String> {

	// An absent table and an empty table are the same answer: nothing
	// published, which `Row::Bytes` already answers with an empty list.
	let Row = Tabular::Row::Bytes(Read, Table::Artefact)?;

	let mut Out:Vec<Published> = Tabular::Row::Parse(Row, |Key, Bytes| {
		let Text = S!(Try(std::str::from_utf8(Bytes)))?.to_string();

		let Value:serde_json::Value = S!(Try(serde_json::from_str(&Text)))?;

		let Field = |Name:&str| -> String { S!(Owned(Value, Name, "")) };

		// A record whose schema major this build does not know is refused
		// by name: its digest may have been computed under a different
		// definition, and two incomparable identities silently mixed is the
		// defect the schema id prevents.
		let Schema = Field("Schema");

		if Schema != crate::Publish::SCHEMA {
			return Err(format!(
				"artefact `{}` carries schema `{}`, this build writes `{}`",

				Key,

				Schema,

				crate::Publish::SCHEMA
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
