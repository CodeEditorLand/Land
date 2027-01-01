//! # LibraryStore::Derived::Migration::Run: persist every pending migration
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<(String, bool)>, String>` MUST call
//!   `Derived::Migration::Apply` for every kind in `Kind::All` order and return
//!   one `(Kind, true)` entry per migrated kind; an absent store returns an
//!   empty vector.
//!
//! ## Limits
//!
//! - Kinds are migrated one at a time, each in its own atomic replace; a
//!   failure leaves the kinds already migrated at their current schema.

/// Persist every pending migration, in stable kind order.
pub fn Fn(Store: &Path) -> Result<Vec<(String, bool)>, String> {
	let mut Out: Vec<(String, bool)> = Vec::new();

	if !Store.is_file() {
		return Ok(Out);
	}

	for Kind in Kind::All() {
		if Apply::Fn(Store, Kind)? {
			Out.push((Kind.Name().to_string(), true));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::Apply;
use crate::Derived::Kind;
