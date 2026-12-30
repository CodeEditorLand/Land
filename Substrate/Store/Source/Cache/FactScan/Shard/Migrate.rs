//! # LibraryStore::Cache::FactScan::Shard::Migrate: adopt a legacy single-database cache into shards
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> Result<usize, String>`: when the legacy
//!   `<Configuration.Directory>/records.redb` database is absent, returns
//!   `Ok(0)` and leaves everything untouched (no directory or shard is
//!   created).
//! - When the legacy database exists, every row is copied into its shard: a
//!   well-formed `LFC1` record routes to `Of::Relative(Envelope.Relative)`;
//!   an undecodable, foreign or raw row keeps its record bytes in `Other`.
//!   Each shard is opened strictly, written through `Session::Write_Raw` (so
//!   identical record bytes are an idempotent no-op), flushed explicitly and
//!   closed, and only after every flush succeeds is the legacy `records.redb`
//!   file removed.
//! - Rollback safety: shard databases that did not exist before this call are
//!   removed (and their shard directory when empty) when the copy or flush
//!   fails, so a failed migration leaves only pre-existing shard databases and
//!   the untouched legacy file for an idempotent retry. Pre-existing shards
//!   keep their idempotent writes; the legacy file stays until a copy succeeds
//!   and its removal succeeds (a removal failure leaves complete shards plus
//!   the legacy file, and a retry copies identical bytes and retries removal).
//! - No JSON artifact is written; the only files are the existing shard
//!   `records.redb` databases.
//!
//! ## Limits
//!
//! - The legacy database is read once through the shared read-only open; a
//!   legacy database that is corrupt or locked fails the migration and stays
//!   in place. Record write timestamps are re-stamped by the shard sessions
//!   (the cache is advisory and age only drives pruning).
//! - A corrupt shard database that fails to open is not deleted (it may be a
//!   live writer); the migration fails, new shards are rolled back and the
//!   legacy file stays for a later retry. Rest's migration verifier repairs
//!   per-shard manifests/indexes after the Store copy.

/// Copy a legacy single-database cache into the source-group shards.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::Struct,
) -> Result<usize, String> {
	let Legacy_Path = super::super::Path::Fn(Configuration);

	if !Legacy_Path.is_file() {
		return Ok(0);
	}

	let Pre_Existing:BBTreeSet<Enum> = super::All::Fn()
		.into_iter()
		.filter(|Shard| super::Path::Fn(Configuration, *Shard).is_file())
		.collect();

	let Migrated = match Copy(Configuration, &Legacy_Path) {
		Ok(Count) => Count,

		Err(Why) => {
			Rollback(Configuration, &Pre_Existing);

			return Err(Why);
		},
	};

	std::fs::remove_file(&Legacy_Path).map_err(|Why| {
		format!(
			"remove migrated legacy cache `{}`: {Why}",
			Legacy_Path.display()
		)
	})?;

	Ok(Migrated)
}

/// Copy every legacy row into its shard and flush every touched shard.
fn Copy(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Legacy_Path:&std::path::Path,
) -> Result<usize, String> {
	let Database = Tabular::Storage::Open::Access::Read::Fn(Legacy_Path)?;

	let Read = Database
		.begin_read()
		.map_err(|Why| format!("legacy cache begin read: {Why}"))?;

	let mut Shards:BBTreeMap<Enum, super::super::Session::Struct> =
		BBTreeMap::new();

	let mut Migrated = 0usize;

	match Read.open_table(Tabular::Storage::Table::Cache::FactScan::Const) {
		Ok(Table) => {
			for Each in Table
				.iter()
				.map_err(|Why| format!("legacy cache iterate: {Why}"))?
			{
				let (Key, Value) = Each
					.map_err(|Why| format!("legacy cache iterate row: {Why}"))?;

				let Key = Key.value().to_string();

				let Stored = Value.value();

				let Record_Bytes = super::super::Record::Record_Bytes(Stored)
					.unwrap_or(Stored);

				let Shard = super::super::Record::Decode(Record_Bytes, &Key)
					.map(|Envelope| super::Of::Relative(&Envelope.Relative))
					.unwrap_or(Enum::Other);

				if !Shards.contains_key(&Shard) {
					let Shard_Configuration =
						super::Configuration::Fn(Configuration, Shard);

					let Session =
						super::super::Session::Open(&Shard_Configuration)?;

					Shards.insert(Shard, Session);
				}

				if let Some(Session) = Shards.get_mut(&Shard) {
					Session.Write_Raw(&Key, Record_Bytes)?;
				}

				Migrated += 1;
			}
		},

		Err(redb::TableError::TableDoesNotExist(_)) => {},

		Err(Why) => {
			return Err(format!("legacy cache open table: {Why}"));
		},
	}

	drop(Read);

	drop(Database);

	for (_, Session) in Shards.iter() {
		Session.Flush()?;
	}

	drop(Shards);

	Ok(Migrated)
}

/// Remove shard databases created by a failed copy; pre-existing shards stay.
fn Rollback(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Pre_Existing:&BBTreeSet<Enum>,
) {
	for Shard in super::All::Fn() {
		if Pre_Existing.contains(&Shard) {
			continue;
		}

		let Path = super::Path::Fn(Configuration, Shard);

		if std::fs::remove_file(&Path).is_ok() {
			if let Some(Directory) = Path.parent() {
				let _ = std::fs::remove_dir(Directory);
			}
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use redb::{ReadableDatabase, ReadableTable};

use super::Enum;
