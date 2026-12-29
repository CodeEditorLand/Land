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

/// Read every published artefact.
pub fn Fn(Store:&Path) -> Result<Vec<Published>, String> {
	S!(Guard(
		Store.is_file(),
		format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		)
	));

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	Row::Fn(&Read)
}

pub mod One;

pub mod Row;

use std::path::Path;

use redb::ReadableDatabase;
use Tabular::Storage::Table;

use crate::Runtime::Publish::Published::Struct as Published;
