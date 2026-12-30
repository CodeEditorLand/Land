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

	let Snapshot = super::Snapshot::Fn(Store)?;

	let mut Out:Vec<Row::Type> = Vec::new();

	for Kind in Kind::All() {
		Out.extend(Snapshot.Read(Kind)?);
	}

	Ok(Out)
}

use std::path::Path;

use crate::Derived::{Kind, Row};
