//! # LibraryStore::Runtime::Ask: every artefact the store holds
//!
//! ## Contract
//!
//! - `Ask` MUST be the one reader of the artefact table; `Poll`, `Claim` and
//!   tools MUST ask it, never parse the table themselves.
//! - `Ask::One` MUST answer one `Element/Kind` with one keyed `Table.get`;
//!   `Ask::Fn` remains the full-table reader.
//! - An absent store MUST be refused by name; a row that does not decode MUST
//!   be reported, never skipped.
//!
//! ## Limits
//!
//! - One parse, one shape; three readers over one table are three chances to
//!   disagree.
//! - No second artefact reader.

/// Read every published artefact from the active transaction, the active read
/// scope's snapshot or one read-only snapshot.
pub fn Fn(Store:&Path) -> Result<Vec<Published>, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	Row::Parse_Rows(crate::Foundation::Family::Snapshot::Rows(
		Store,

		Table::Structure::Record::Artefact::Const,
	)?)
}

pub mod One;

pub mod Row;

use std::path::Path;

use Tabular::Storage::Table;

use crate::Runtime::Publish::Published::PublishPublished as Published;
