//! # LibraryStore::Derived::Migration::Stored: the stored schema version of one kind
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Kind>) -> Result<Option<u32>, String>` MUST return `None`
//!   when the store file is absent or the kind has no `Metadata/derived/<Kind>`
//!   row, and MUST parse the stored `Schema` tag with
//!   `Derived::Migration::Version` otherwise.
//!
//! ## Limits
//!
//! - Read-only; no migration is applied.

/// The stored schema version of one derived kind.
pub fn Fn(
	Store: &Path,

	Kind: Kind::DerivedKindEnum,
) -> Result<Option<u32>, String> {
	if !Store.is_file() {
		return Ok(None);
	}

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Inner
		.begin_read()
		.map_err(|Problem| format!("begin migration read: {Problem}"))?;

	let Key = format!("Metadata/derived/{}", Kind.Name());

	let Bytes = match Read.open_table(
		Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
	) {
		Ok(Table) => {
			Table
				.get(Key.as_str())
				.map_err(|Problem| format!("read `{Key}`: {Problem}"))?
				.map(|Guard| Guard.value().to_vec())
		},

		Err(redb::TableError::TableDoesNotExist(_)) => None,

		Err(Problem) => return Err(format!("open Metadata table: {Problem}")),
	};

	let Some(Bytes) = Bytes else {
		return Ok(None);
	};

	let Metadata: serde_json::Value =
		crate::Foundation::Metadata::Decode(&Bytes)
			.map_err(|Problem| format!("decode `{Key}`: {Problem}"))?;

	let Stored =
		Metadata.get("Schema").and_then(|Each| Each.as_str()).unwrap_or("");

	Ok(Some(super::Version::Fn(Kind, Stored)?))
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Derived::Kind;
