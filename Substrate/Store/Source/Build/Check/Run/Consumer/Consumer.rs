//! # LibraryStore::Build::Check::Run::Consumer::Consumer: consumer rows name a real service and a known context
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Consumer_Names_A_Service` for a consumer whose service key is
//!   absent from the `Service` table, and `Every_Consumer_Names_A_Context` for
//!   an unknown context; an empty consumer table is fine.
//!
//! ## Limits
//!
//! - Reads the `Consumer` and `Service` rows.

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;

/// Consumer rows name a real service and a known context.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every consumer row names a service row key that exists and a known
	// context; an empty table (no facts pass yet) is fine.
	{
		let Rows = S!(crate::Projection::Consumer::Read(Store) |> Default);

		if !Rows.is_empty() {
			let Services = S!(crate::Contract::Service::Read(Store) |> Default);

			let Keys:bbtree::unsync::BBTreeSet<String> = Services
				.iter()
				.map(|Each| format!("{}@{}", Each.ID, Each.Module))
				.collect();

			for Row in &Rows {
				if !Keys.contains(&Row.Service) {
					Out.push(One(
						"Every_Consumer_Names_A_Service",
						&format!("{}/{}", Row.Service, Row.Module),
						"Error",
						"consumer names a service row that does not exist",
					));
				}

				if !matches!(
					Row.Context.as_str(),
					"node"
						| "electron-main"
						| "electron-utility"
						| "electron-browser"
						| "worker"
						| "browser/common"
				) {
					Out.push(One(
						"Every_Consumer_Names_A_Context",
						&format!("{}/{}", Row.Service, Row.Module),
						"Error",
						"consumer has an unknown context",
					));
				}
			}
		}
	}

	Ok(Out)
}
