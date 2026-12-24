//! # LibraryStore::Build::Check::Run::Procedure::Every_Stub_Route_Has_A_Decision: every stub route has a Stub decision
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Stub_Route_Has_A_Decision` for a route in state `Stub` with no
//!   `Decision` row of kind `Stub` naming it.
//!
//! ## Limits
//!
//! - Reads the `Route` and `Decision` rows.

/// Every stub route has a Stub decision.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	let Routes = crate::Contract::Route::Read(Store)?;

	// A route in state `Stub` is a decision, not an accident: every stub route
	// must carry a `Stub` decision naming it.
	let Decisions = S!(crate::Workflow::Decision::Read(Store) |> Default);

	for Route in &Routes {
		if Route.State != "Stub" {
			continue;
		}

		let Subject = format!("Substrate/Store::Route::{}", Route.Command);

		let Named = Decisions
			.iter()
			.any(|Each| Each.Kind == "Stub" && Each.Subject == Subject);

		if !Named {
			Out.push(One(
				"Every_Stub_Route_Has_A_Decision",
				&Route.Command,
				"Error",
				"stub route has no Stub decision naming it",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
