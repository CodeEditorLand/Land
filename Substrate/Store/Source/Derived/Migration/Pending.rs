//! # LibraryStore::Derived::Migration::Pending: stored schema versions behind or ahead of declared
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<(String, u32, u32)>, String>` MUST return one
//!   `(Kind, Stored, Current)` entry per derived kind whose stored metadata
//!   schema version differs from the declared version; an absent store or a
//!   kind without metadata yields no entry.
//!
//! ## Limits
//!
//! - Read-only report; `Derived::Migration::Run` persists the pending steps.

/// Every derived kind whose stored schema version differs from the declared
/// one.
pub fn Fn(Store: &Path) -> Result<Vec<(String, u32, u32)>, String> {
	let mut Out: Vec<(String, u32, u32)> = Vec::new();

	if !Store.is_file() {
		return Ok(Out);
	}

	for Kind in Kind::All() {
		let Some(Stored) = Stored::Fn(Store, Kind)? else {
			continue;
		};

		let Current = Schema::For::Fn(Kind).Version;

		if Stored != Current {
			Out.push((Kind.Name().to_string(), Stored, Current));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::Stored;
use crate::Derived::{Kind, Schema};
