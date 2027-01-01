//! # LibraryStore::Derived::Read::All: load every derived kind in one open
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Row::DerivedRowType>, String>` MUST open the
//!   store read-only once and return every row of every kind, sorted by kind
//!   then key. The kinds are independent verified reads over the one read
//!   transaction, so they read concurrently on rayon's pool and are collected
//!   in kind order; the returned rows are identical to a sequential pass.
//!
//! ## Limits
//!
//! - Holds every row in memory; use `Read::Fn` for one kind.

/// Read every derived kind, sorted by kind then key.
pub fn Fn(Store: &Path) -> Result<Vec<Row::DerivedRowType>, String> {
	let Snapshot = super::Snapshot::Fn(Store)?;

	// Each kind is an independent verified table read over the one read
	// transaction (redb read transactions allow concurrent readers), so the
	// kinds read concurrently and are folded in kind order below.
	let Done: Vec<Result<Vec<Row::DerivedRowType>, String>> =
		Kind::All().par_iter().map(|Kind| Snapshot.Read(*Kind)).collect();

	let mut Out: Vec<Row::DerivedRowType> = Vec::new();

	for Each in Done {
		Out.extend(Each?);
	}

	Ok(Out)
}

use std::path::Path;

use rayon::prelude::*;

use crate::Derived::{Kind, Row};
