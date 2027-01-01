//! # LibraryStore::Build::Check::Run::Family::Check_Consistent: the Check table, its evaluators and the family checks agree
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Check_Consistent` for a missing or stale `Check` table row,
//!   `Every_Family_Has_A_Consistent_Check` for a family with no derived check,
//!   `Every_Check_Has_An_Evaluator` for a declared id with no evaluator, and
//!   `Every_Evaluator_Is_A_Check` for an evaluator id that is not declared.
//!
//! ## Limits
//!
//! - The evaluator set comes from `Check::Evaluators`; family checks count as
//!   evaluated by the generic family pass.

/// The Check table, its evaluators and the family checks agree.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	let Stored_Checks:bbtree::unsync::BBTreeSet<String> = S!(super::super::super::super::Read(Store)
		|> Default
		|> Into
		|> Map(|Each| Each.ID)
		|> Collect);

	let Declared_Checks:bbtree::unsync::BBTreeSet<String> =
		super::super::super::super::Defaults()
			.into_iter()
			.map(|Each| Each.ID)
			.collect();

	for Family in crate::Foundation::Family::All::Fn() {
		if !Declared_Checks.contains(&Family.Check()) {
			Out.push(One(
				"Every_Family_Has_A_Consistent_Check",

				&Family.Name(),

				"Error",

				"family has no derived consistent check",
			));
		}
	}

	let Evaluated:bbtree::unsync::BBTreeSet<String> =
		super::super::super::super::Evaluators::Fn()
			.iter()
			.map(|Each| Each.to_string())
			.chain(
				crate::Foundation::Family::All::Fn()
					.into_iter()
					.map(|Each| Each.Check()),
			)
			.collect();

	for Each in super::super::super::super::Defaults() {
		if !Evaluated.contains(&Each.ID) {
			Out.push(One(
				"Every_Check_Has_An_Evaluator",

				&Each.ID,

				"Error",

				"declared check has no evaluator in Check::Run",
			));
		}
	}

	for Each in super::super::super::super::Evaluators::Fn() {
		if !Declared_Checks.contains(&Each) {
			Out.push(One(
				"Every_Evaluator_Is_A_Check",

				&Each,

				"Error",

				"evaluator in Check::Run has no declared check id",
			));
		}
	}

	for Missing in Declared_Checks.difference(&Stored_Checks) {
		Out.push(One(
			"Check_Consistent",

			Missing,

			"Error",

			"declared check is not in the Check table",
		));
	}

	for Stale in Stored_Checks.difference(&Declared_Checks) {
		Out.push(One(
			"Check_Consistent",

			Stale,

			"Error",

			"check is in the table but no longer declared",
		));
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
