//! # LibraryStore::Derived::Collect: garbage-collect orphan derived metadata and retired tables
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Outcome, String>` MUST remove `Metadata/derived/*`
//!   and `Metadata/derived/*/digest` rows whose kind label is not in
//!   `Kind::All`, remove a `/digest` row whose base metadata row is absent, and
//!   drop redb tables whose name starts with `Derived` and is not the table of
//!   a registered kind.
//! - All removals MUST commit in one write transaction; the outcome reports the
//!   counts of metadata rows removed and tables dropped.
//!
//! ## Limits
//!
//! - Never removes rows of a registered kind or a non-`Derived` table.
//! - Dropping a table frees its pages for reuse in redb's free-page tree;
//!   `Derived::Compact` schedules compaction when reclaimable bytes, free-page
//!   ratio and write amplification pass its thresholds.

/// What one garbage collection removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outcome {
	/// Number of orphan or stale metadata rows removed.
	pub Metadata_Removed: usize,

	/// Number of retired `Derived*` tables dropped.
	pub Tables_Dropped: usize,
}

/// Remove orphan derived metadata and retired derived tables.
pub fn Fn(Store: &Path) -> Result<Outcome, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing to collect",
			Store.display()
		));
	}

	let DB = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = DB
		.begin_write()
		.map_err(|Problem| format!("begin collect write: {Problem}"))?;

	let Tables: Vec<redb::UntypedTableHandle> = Write
		.list_tables()
		.map_err(|Problem| format!("list collect tables: {Problem}"))?
		.collect();

	let Known: BBTreeSet<String> =
		Kind::All().into_iter().map(|Each| Each.Name().to_string()).collect();

	let Known_Tables: BBTreeSet<String> = Kind::All()
		.into_iter()
		.map(|Each| Each.Table().name().to_string())
		.collect();

	let Prefix = "Metadata/derived/";

	let mut Metadata_Keys: Vec<String> = Vec::new();

	if Tables.iter().any(|Each| Each.name() == "Metadata") {
		let Metadata = Write
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

		for Each in Metadata
			.iter()
			.map_err(|Problem| format!("iterate Metadata table: {Problem}"))?
		{
			let (Key, _) = Each
				.map_err(|Problem| format!("read Metadata table: {Problem}"))?;

			let Key = Key.value().to_string();

			if Key.starts_with(Prefix) {
				Metadata_Keys.push(Key);
			}
		}
	}

	let mut Remove: BBTreeSet<String> = BBTreeSet::new();

	for Key in &Metadata_Keys {
		let Suffix = &Key[Prefix.len()..];

		let (Label, Is_Digest) = match Suffix.strip_suffix("/digest") {
			Some(Base) => (Base, true),

			None => (Suffix, false),
		};

		if !Known.contains(Label) {
			Remove.insert(Key.clone());
		} else if Is_Digest {
			let Base_Key = format!("{Prefix}{Label}");

			if !Metadata_Keys.iter().any(|Each| Each == &Base_Key) {
				Remove.insert(Key.clone());
			}
		}
	}

	let mut Metadata_Removed = 0usize;

	if !Remove.is_empty() {
		let mut Metadata = Write
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

		for Key in &Remove {
			Metadata.remove(Key.as_str()).map_err(|Problem| {
				format!("remove metadata `{Key}`: {Problem}")
			})?;

			Metadata_Removed += 1;
		}
	}

	let mut Tables_Dropped = 0usize;

	for Handle in Tables {
		let Name = Handle.name().to_string();

		if Name.starts_with("Derived") && !Known_Tables.contains(&Name) {
			if Write
				.delete_table(Handle)
				.map_err(|Problem| format!("drop table `{Name}`: {Problem}"))?
			{
				Tables_Dropped += 1;
			}
		}
	}

	Write
		.commit()
		.map_err(|Problem| format!("commit collect write: {Problem}"))?;

	Ok(Outcome { Metadata_Removed, Tables_Dropped })
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use redb::{ReadableTable, TableHandle};

use super::Kind;
