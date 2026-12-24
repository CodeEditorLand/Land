//! # LibraryStore::Build::Check::Run::Boundary::Every_Boundary_Names_A_Service: every boundary names an existing service
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Boundary_Names_A_Service` for a `Boundary` row whose service key is
//!   absent from the `Service` table.
//!
//! ## Limits
//!
//! - Reads the `Boundary` and `Service` rows.

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;

/// Every boundary names an existing service.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every boundary names a service that exists in the Service table.
	{
		let Services:bbtree::unsync::BBTreeSet<String> = S!(crate::Contract::Service::Read(Store)
			|> Default
			|> Into
			|> Map(|Each| Each.Key())
			|> Collect);

		for Each in S!(crate::Interface::Boundary::Read(Store) |> Default) {
			if !Services.contains(&Each.Service) {
				Out.push(One(
					"Every_Boundary_Names_A_Service",
					&Each.Service,
					"Error",
					"boundary names a service absent from the Service table",
				));
			}
		}
	}

	Ok(Out)
}
