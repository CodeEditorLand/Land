//! # Store::Ask: every artefact the store holds
//!
//! ## What this is
//!
//! The one reader. `Poll` asks it a question about needs, `Claim` asks it which
//! artefacts exist, and a tool prints it. None of them parses the table itself.
//!
//! ## Why it exists
//!
//! Three readers over one table is three chances to disagree about what a
//! record means - and this project has already paid for that class of defect
//! (`BuiltIn` against the placement list, `SourceType` in three helpers). One
//! parse, one shape.
//!
//! ## What it refuses
//!
//! - An absent store: refused by name. "No store" and "no artefacts" are
//!   different answers, and only one of them means an Element may proceed.
//! - A row that does not decode: reported, never skipped. A skipped artefact
//!   makes a consumer believe it has everything.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::{Publish::Published, Table};

/// Read every published artefact.
pub fn Fn(Store:&Path) -> Result<Vec<Published>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = redb::Database::open(Store)
		.map_err(|Each| format!("{}: {Each}", Store.display()))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	Rows(&Read)
}

/// Read every published artefact from an already-open read transaction.
///
/// The one parse of the artefact table: `Ask::Fn` and `Snapshot::Load` both
/// call it, so a record cannot mean two things to two readers.
pub fn Rows(Read:&redb::ReadTransaction) -> Result<Vec<Published>, String> {
	let mut Out:Vec<Published> = Vec::new();

	// An absent table and an empty table are the same answer: nothing
	// published.
	if let Ok(At) = Read.open_table(Table::Artefact) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let Text = std::str::from_utf8(Bytes.value())
				.map_err(|Problem| format!("{Problem}"))?
				.to_string();

			let Value:serde_json::Value = serde_json::from_str(&Text)
				.map_err(|Problem| format!("{Problem}"))?;

			let Field = |Name:&str| -> String {
				Value
					.get(Name)
					.and_then(|One| One.as_str())
					.unwrap_or_default()
					.to_string()
			};

			// A record whose schema major this build does not know is refused
			// by name: its digest may have been computed under a different
			// definition, and two incomparable identities silently mixed is the
			// defect the schema id prevents.
			let Schema = Field("Schema");

			if Schema != crate::Publish::SCHEMA {
				return Err(format!(
					"artefact `{}` carries schema `{}`, this build writes `{}`",
					Key.value(),
					Schema,
					crate::Publish::SCHEMA
				));
			}

			let Element = Field("Element");

			if Element.is_empty() {
				return Err(format!(
					"artefact `{}` does not name its element",
					Key.value()
				));
			}

			Out.push(Published {
				Element,

				Kind:Field("Kind"),

				At:Field("At"),

				Digest:Field("Digest"),

				Variant:Field("Variant"),
			});
		}
	}

	Out.sort_by(|A, B| {
		(A.Element.clone(), A.Kind.clone())
			.cmp(&(B.Element.clone(), B.Kind.clone()))
	});

	Ok(Out)
}
