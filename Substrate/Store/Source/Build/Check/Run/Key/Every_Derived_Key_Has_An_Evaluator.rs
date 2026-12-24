//! # LibraryStore::Build::Check::Run::Key::Every_Derived_Key_Has_An_Evaluator: every derived key family has an evaluator
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: probes each
//!   `Derived::Families` entry with an impossible id and reports
//!   `Every_Derived_Key_Has_An_Evaluator` when the probe resolves or refuses as
//!   "has no derived evaluator".
//!
//! ## Limits
//!
//! - A probe that refuses for another reason passes.

/// Every derived key family has an evaluator.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every derived key family has an evaluator: probing an impossible id
	// must be refused as absent, never as "no derived evaluator".
	for Family in crate::Lifecycle::Derived::Families::Const {
		match crate::Lifecycle::Derived::Eval::Fn(Store, Family, "___probe___") {
			Ok(_) => {
				Out.push(One(
					"Every_Derived_Key_Has_An_Evaluator",
					Family,
					"Error",
					"a probe id unexpectedly resolved to a derived value",
				))
			},

			Err(Why) if Why.contains("has no derived evaluator") => {
				Out.push(One(
					"Every_Derived_Key_Has_An_Evaluator",
					Family,
					"Error",
					"derived family has no evaluator in Derived::Eval",
				))
			},

			Err(_) => {},
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
