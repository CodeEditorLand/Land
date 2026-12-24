//! # LibraryStore::Build::Check::Run::Family::Every_Reducer_Has_A_Dispatcher: every Store reducer has a dispatcher arm
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: requires each
//!   Store-owned reducer id to appear as a `"ID" =>` arm in the `Reducer::Run`
//!   dispatcher; reports `Every_Reducer_Has_A_Dispatcher` for a missing arm.
//!
//! ## Limits
//!
//! - Scans the `Reducer/Run/Inner.rs` source text; not a parse.

/// Every Store reducer has a dispatcher arm.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A Store-owned reducer the kernel declares but cannot dispatch is a
	// registered id that fails only when someone runs it. The dispatcher is
	// the `Reducer::Run::Inner` match: a Store reducer's id appears there as a
	// match arm (`"ID" =>`), which the declaration tuple does not contain.
	const Reducer_Source:&str = include_str!("../../../../Flow/Reducer/Run/Inner.rs");

	for Declared in crate::Flow::Reducer::Defaults() {
		if Declared.Element != "Store" {
			continue;
		}

		if !Reducer_Source.contains(&format!("\"{}\" =>", Declared.ID)) {
			Out.push(One(
				"Every_Reducer_Has_A_Dispatcher",
				&Declared.ID,
				"Error",
				"Store reducer has no dispatcher arm in Reducer::Run",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
