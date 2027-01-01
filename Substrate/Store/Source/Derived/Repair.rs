//! # LibraryStore::Derived::Repair: verify the store file and re-seal derived metadata
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Outcome, String>` MUST refuse an absent store, run
//!   redb's integrity check and repair through
//!   `Tabular::Storage::Open::Access::Repair`, then re-seal the metadata of
//!   every registered kind whose table exists: decode and validate every row,
//!   verify the row kind and key, and write `Metadata/derived/<Kind>` plus
//!   `Metadata/derived/<Kind>/digest` with the declared schema, canonical
//!   digest, algorithm tag, row count and sorted provenance.
//! - A missing, unparseable or stale metadata row MUST be rebuilt from the
//!   rows; a metadata row whose schema version is ahead of the declared version
//!   MUST be refused, and a behind version MUST be refused with a message to
//!   run the derived migration first (repair never skips a migration step).
//! - Metadata rows of unregistered kinds and metadata rows whose kind table is
//!   absent MUST be removed; a row that fails to decode or validate MUST be
//!   refused, never silently dropped.
//!
//! ## Limits
//!
//! - Physical repair is redb's; derived repair only re-seals metadata and never
//!   invents or drops a row. Retired tables are removed by `Derived::Collect`.

/// What one repair changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outcome {
	/// Whether redb's integrity check found the file clean.
	pub Integrity_Clean: bool,

	/// Number of registered kind metadata rows re-sealed from their tables.
	pub Kinds_Sealed: usize,

	/// Number of orphan or stale metadata rows removed.
	pub Metadata_Removed: usize,
}

/// Verify and repair the store file, then re-seal derived metadata from rows.
pub fn Fn(Store: &Path) -> Result<Outcome, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing to repair",
			Store.display()
		));
	}

	let Integrity_Clean = Tabular::Storage::Open::Access::Repair::Fn(Store)?;

	let mut Kinds_Sealed = 0usize;

	let mut Metadata_Removed = 0usize;

	let DB = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = DB
		.begin_write()
		.map_err(|Problem| format!("begin repair write: {Problem}"))?;

	let Tables: Vec<redb::UntypedTableHandle> = Write
		.list_tables()
		.map_err(|Problem| format!("list repair tables: {Problem}"))?
		.collect();

	let Names: BBTreeSet<String> =
		Tables.iter().map(|Each| Each.name().to_string()).collect();

	let Prefix = "Metadata/derived/";

	let mut Existing: BBTreeMap<String, Vec<u8>> = BBTreeMap::new();

	if Names.contains("Metadata") {
		let Metadata = Write
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

		for Each in Metadata
			.iter()
			.map_err(|Problem| format!("iterate Metadata table: {Problem}"))?
		{
			let (Key, Value) = Each
				.map_err(|Problem| format!("read Metadata table: {Problem}"))?;

			let Key = Key.value().to_string();

			if Key.starts_with(Prefix) {
				Existing.insert(Key, Value.value().to_vec());
			}
		}
	}

	let mut Remove: BBTreeSet<String> = BBTreeSet::new();

	let mut Writes: BBTreeMap<String, Vec<u8>> = BBTreeMap::new();

	for Kind in Kind::All() {
		let Metadata_Key = format!("Metadata/derived/{}", Kind.Name());

		let Digest_Key = format!("Metadata/derived/{}/digest", Kind.Name());

		let Table_Name = Kind.Table().name().to_string();

		if !Names.contains(&Table_Name) {
			if Existing.contains_key(&Metadata_Key) {
				Remove.insert(Metadata_Key);
			}

			if Existing.contains_key(&Digest_Key) {
				Remove.insert(Digest_Key);
			}

			continue;
		}

		if let Some(Bytes) = Existing.get(&Metadata_Key) {
			if let Ok(Metadata) = crate::Foundation::Metadata::Decode(Bytes) {
				let Stored = Metadata
					.get("Schema")
					.and_then(|Each| Each.as_str())
					.unwrap_or("");

				if let Ok(Version) = super::Migration::Version::Fn(Kind, Stored)
				{
					let Current = Schema::For::Fn(Kind).Version;

					if Version > Current {
						return Err(format!(
							"derived kind `{}` metadata schema `{Stored}` is newer than `{}`",
							Kind.Name(),
							Kind.Schema()
						));
					}

					if Version < Current {
						return Err(format!(
							"derived kind `{}` metadata schema `{Stored}` is behind `{}`; run the derived migration before repair",
							Kind.Name(),
							Kind.Schema()
						));
					}
				}
			}
		}

		let mut Rows_Count = 0usize;

		let mut Hasher = Hosted::Digest::Rows::Builder::New();

		let mut Provenance: BBTreeSet<String> = BBTreeSet::new();

		{
			let Table = Write.open_table(Kind.Table()).map_err(|Problem| {
				format!("open derived table `{}`: {Problem}", Kind.Name())
			})?;

			for Each in Table.iter().map_err(|Problem| {
				format!("iterate derived table `{}`: {Problem}", Kind.Name())
			})? {
				let (Key_Guard, Bytes_Guard) = Each.map_err(|Problem| {
					format!("read derived table `{}`: {Problem}", Kind.Name())
				})?;

				let Key = Key_Guard.value();

				let Raw = Bytes_Guard.value();

				let Row = Codec::Decode_View(Raw).map_err(|Problem| {
					format!(
						"derived table `{}` row `{}`: {Problem}",
						Kind.Name(),
						Key
					)
				})?;

				if Row.Kind != Kind {
					return Err(format!(
						"derived table `{}` holds a `{}` row at `{}`",
						Kind.Name(),
						Row.Kind.Name(),
						Key
					));
				}

				if Row.Key != Key {
					return Err(format!(
						"derived table `{}` key `{}` does not match row key `{}`",
						Kind.Name(),
						Key,
						Row.Key
					));
				}

				Schema::Validate::Inspect(&Row)?;

				if !Provenance.contains(Row.Provenance) {
					Provenance.insert(Row.Provenance.to_string());
				}

				Rows_Count += 1;

				Hasher.Row(Key, Raw);
			}
		}

		let Row_Digest = Hasher.Finish();

		let Metadata = serde_json::json!({
			"Digest": Row_Digest,
			"DigestAlgorithm": Digest::Algorithm,
			"Provenance": Provenance.into_iter().collect::<Vec<_>>().join(","),
			"Rows": Rows_Count,
			"Schema": Kind.Schema(),
			"Scope": "global",
		});

		let Metadata_Bytes =
			crate::Foundation::Metadata::Encode(&Metadata_Key, &Metadata)
				.map_err(|Problem| {
					format!(
						"encode derived metadata `{}`: {Problem}",
						Kind.Name()
					)
				})?;

		let Digest_Bytes = crate::Foundation::Metadata::Encode(
			&Digest_Key,
			&serde_json::json!({ "Digest": Row_Digest }),
		)
		.map_err(|Problem| {
			format!("encode derived digest `{}`: {Problem}", Kind.Name())
		})?;

		Writes.insert(Metadata_Key, Metadata_Bytes);

		Writes.insert(Digest_Key, Digest_Bytes);

		Kinds_Sealed += 1;
	}

	for Key in Existing.keys() {
		let Suffix = &Key[Prefix.len()..];

		let Label = Suffix.strip_suffix("/digest").unwrap_or(Suffix);

		if !Kind::All().into_iter().any(|Each| Each.Name() == Label) {
			Remove.insert(Key.clone());
		}
	}

	let mut Metadata = Write
		.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
		)
		.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

	for Key in &Remove {
		if Existing.contains_key(Key) {
			Metadata.remove(Key.as_str()).map_err(|Problem| {
				format!("remove metadata `{Key}`: {Problem}")
			})?;

			Metadata_Removed += 1;
		}
	}

	for (Key, Bytes) in &Writes {
		Metadata
			.insert(Key.as_str(), Bytes.as_slice())
			.map_err(|Problem| format!("write metadata `{Key}`: {Problem}"))?;
	}

	drop(Metadata);

	Write
		.commit()
		.map_err(|Problem| format!("commit repair write: {Problem}"))?;

	Ok(Outcome { Integrity_Clean, Kinds_Sealed, Metadata_Removed })
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use redb::{ReadableTable, TableHandle};

use super::{Codec, Digest, Kind, Schema};
