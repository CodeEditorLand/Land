//! # LibraryStore::Derived::Read::All: load every derived kind in one open
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Row::Type>, String>` MUST open the store
//!   read-only once and return every row of every kind, sorted by kind then
//!   key.
//!
//! ## Limits
//!
//! - Holds every row in memory; use `Read::Fn` for one kind.

/// Read every derived kind, sorted by kind then key.
pub fn Fn(Store:&Path) -> Result<Vec<Row::Type>, String> {

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Inner
		.begin_read()
		.map_err(|Problem| format!("begin derived read: {Problem}"))?;

	let mut Out:Vec<Row::Type> = Vec::new();

	for Kind in Kind::All() {
		Out.extend(super::Read_Kind(&Read, Kind)?);
	}

	Ok(Out)
}

use std::path::Path;

use redb::ReadableDatabase;

use crate::Derived::{Kind, Row};
