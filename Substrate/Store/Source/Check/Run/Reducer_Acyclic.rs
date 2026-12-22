//! # LibraryStore::Check::Run::Reducer_Acyclic: the reducer graph has no cycle
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Reducer_Acyclic` when `Cascade::Run::Order` refuses a cycle in the
//!   reducer graph.
//!
//! ## Limits
//!
//! - Delegates the ordering to `Cascade::Run::Order`.

use std::path::Path;

use super::super::{Diagnostic, One};

/// The reducer graph has no cycle.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// The reducer graph must be acyclic: the cascade derives its order from
	// Reads/Writes, so a cycle would be a loop with no fixed point.
	if let Err(Why) = crate::Cascade::Run::Order(Store) {
		Out.push(One("Reducer_Acyclic", "Reducer", "Error", &Why));
	}

	Ok(Out)
}
