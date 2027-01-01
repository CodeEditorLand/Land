//! # LibraryStore::Derived::Read::Snapshot: one verified read transaction for many derived kinds
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Type, String>` MUST open the store read-only once
//!   and hold one `ReadOnlyDatabase` and one `ReadTransaction` for every kind
//!   read through the snapshot.
//! - `Read(<Kind>)` MUST apply the same metadata, schema, digest, row-count and
//!   in-memory migration verification as `Read::Fn` and return the same sorted
//!   rows and the same error strings.
//! - An absent table with absent metadata MUST read as an empty vector; rows
//!   without metadata or metadata with a different schema MUST be refused.
//!
//! ## Limits
//!
//! - Read-only snapshot of committed rows; it does not join an active write
//!   transaction. Drop it before opening a write transaction.

/// A single-open read snapshot over every derived kind.
pub struct ReadSnapshotType {
	// Keeps the database handle alive beside the read transaction.
	_Database: redb::ReadOnlyDatabase,

	Read: redb::ReadTransaction,
}

/// Open the store read-only once for many derived-kind reads.
pub fn Fn(Store: &Path) -> Result<ReadSnapshotType, String> {
	let Database = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Database
		.begin_read()
		.map_err(|Problem| format!("begin derived read: {Problem}"))?;

	Ok(ReadSnapshotType { _Database: Database, Read })
}

impl ReadSnapshotType {
	/// Read one derived kind from the snapshot, sorted by key.
	pub fn Read(
		&self,

		Kind: Kind::DerivedKindEnum,
	) -> Result<Vec<Row::DerivedRowType>, String> {
		super::Read_Kind(&self.Read, Kind)
	}
}

use std::path::Path;

use redb::ReadableDatabase;

use crate::Derived::{Kind, Row};
