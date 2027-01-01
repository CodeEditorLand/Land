//! # LibraryStore::Runtime::Ask::One: one artefact by element and kind
//!
//! ## Contract
//!
//! - `Fn(Store, Element, Kind) -> Result<Option<Published>, String>`: reads one
//!   published artefact with a direct keyed lookup on the Artefact table, or
//!   answers `None` when no row is published for `Element/Kind`.
//! - An absent store MUST be refused by name; a row that does not decode MUST
//!   be reported through the same parser as `Ask::Row::Fn`.
//!
//! ## Limits
//!
//! - Reads only the asked row: a malformed row under another key is not parsed.
//! - No second artefact parser: `Ask::Row::Parse` owns the record shape.

/// Read one published artefact by element and kind with a direct keyed lookup.
///
/// # Errors
///
/// Returns the absent-store refusal, the store open error, or the row parse
/// error from `Ask::Row::One`.
pub fn Fn(
	Store:&Path,

	Element:&str,

	Kind:&str,
) -> Result<Option<Published>, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	Row::One(&Read, Element, Kind)
}

use std::path::Path;

use redb::ReadableDatabase;

use crate::Runtime::Publish::Published::PublishPublished as Published;

use super::Row;
