//! # LibraryStore::Derived::Migration::Apply: persist one kind's pending migration atomically
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Kind>) -> Result<bool, String>` MUST return `false` when the
//!   store or kind metadata is absent or the stored version already equals the
//!   declared version; otherwise it MUST read the rows (migrating them in
//!   memory), then replace the kind's table and metadata in one transaction
//!   through `Derived::Replace`, sealing the current schema tag, digest, row
//!   count and provenance.
//! - A stored version ahead of the declared one, or a behind version with no
//!   registered step chain, MUST be refused without changing the store.
//!
//! ## Limits
//!
//! - One kind per call; `Derived::Migration::Run` migrates every kind.

/// Persist the pending migration of one derived kind.
pub fn Fn(Store:&Path, Kind:Kind::DerivedKindEnum) -> Result<bool, String> {

	let Current = Schema::For::Fn(Kind).Version;

	let Some(Stored) = Stored::Fn(Store, Kind)? else {
		return Ok(false);
	};

	if Stored == Current {
		return Ok(false);
	}

	if Stored > Current {
		return Err(format!(
			"derived kind `{}` metadata schema version {Stored} is newer than declared schema version {Current}",

			Kind.Name()
		));
	}

	let Steps = Steps::Fn(Kind, Stored, Current)?;

	if Steps.is_empty() {
		return Err(format!(
			"derived kind `{}` metadata schema version {Stored} is behind declared schema version {Current} and has no migration step",

			Kind.Name()
		));
	}

	let Rows = super::super::Read::Fn(Store, Kind)?;

	super::super::Replace::Fn(Store, Kind, &Rows)?;

	Ok(true)
}

use std::path::Path;

use super::{Steps, Stored};

use crate::Derived::{Kind, Schema};
