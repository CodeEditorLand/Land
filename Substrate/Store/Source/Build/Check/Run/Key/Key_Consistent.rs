//! # LibraryStore::Build::Check::Run::Key::Key_Consistent: the Key table equals Key::Collect
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: compares the stored
//!   `Key` rows with `Key::Collect` and reports a derived-but-missing or
//!   stored-but-stale key as `Key_Consistent`.
//!
//! ## Limits
//!
//! - Reads both sides once; the key sets are compared by difference.

/// The Key table equals Key::Collect.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// The keys table is read once, here: the check below compares it with the
	// derived keys, and reading the table inside the loop reopened the store
	// and parsed every row again for every key.
	let Stored = S!(crate::Inventory::Key::Read(Store) |> Default);

	let Derived = S!(crate::Inventory::Key::Collect(Store) |> Default);

	let Stored_Keys:bbtree::unsync::BBTreeSet<String> = S!(Keyed_List(Stored));

	let Derived_Keys:bbtree::unsync::BBTreeSet<String> =
		S!(Keyed_List(Derived));

	for Missing in Derived_Keys.difference(&Stored_Keys) {
		Out.push(One(
			"Key_Consistent",
			Missing,
			"Error",
			"key is derived but not in the Keys table",
		));
	}

	for Stale in Stored_Keys.difference(&Derived_Keys) {
		Out.push(One(
			"Key_Consistent",
			Stale,
			"Error",
			"key is in the Keys table but no longer derived",
		));
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
