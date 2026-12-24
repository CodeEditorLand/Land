//! # LibraryStore::Build::Check::Run::Procedure::Every_Settled_Step_Has_A_Receipt: a settled procedure plan has its receipt
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: for each procedure whose
//!   steps are all Settled, requires a receipt whose rule is the procedure and
//!   whose output is the plan digest; reports
//!   `Every_Settled_Step_Has_A_Receipt`.
//!
//! ## Limits
//!
//! - Reads the `Step` and `Receipt` rows.

/// A settled procedure plan has its receipt.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A fully settled procedure plan has a receipt whose output is its plan
	// digest and whose rule is the procedure: a plan that ran every hook has
	// one journal entry derived from its step rows, not a missing or stale
	// one.
	{
		let Rows = S!(crate::Workflow::Step::Read(Store) |> Default);

		let Procedures:Vec<String> = Rows
			.iter()
			.map(|Each| Each.Procedure.clone())
			.collect::<bbtree::unsync::BBTreeSet<_>>()
			.into_iter()
			.collect();

		for Procedure in Procedures {
			let Plan:Vec<&crate::Workflow::Step::Type> = Rows
				.iter()
				.filter(|Each| Each.Procedure == Procedure)
				.collect();

			let Settled = !Plan.is_empty()
				&& Plan.iter().all(|Each| Each.Outcome == "Settled");

			if !Settled {
				continue;
			}

			let Plan:Vec<crate::Workflow::Step::Type> =
				Plan.into_iter().cloned().collect();

			let Digest = crate::Workflow::Procedure::Plan_Digest::Fn(&Plan);

			let Prefix:String = Digest.chars().take(12).collect();

			let Found = S!(crate::Workflow::Receipt::Read(Store) |> Default)
				.iter()
				.any(|Each| Each.Rule == Procedure && Each.Output == Digest);

			if !Found {
				Out.push(One(
					"Every_Settled_Step_Has_A_Receipt",
					&format!("{Procedure}/{Prefix}"),
					"Error",
					&format!(
						"settled plan of `{Procedure}` has no receipt for \
						 digest {Prefix}"
					),
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
