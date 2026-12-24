//! # LibraryStore::Build::Check::Run::Consumer::Consumer::Service_Dependents_Match_Consumers: service dependents equal the consumer row count
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: counts consumer rows per
//!   service and reports `Service_Dependents_Match_Consumers` when a service's
//!   `Dependents` differs; empty tables skip.
//!
//! ## Limits
//!
//! - Reads the `Service` and `Consumer` rows.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;

/// Service dependents equal the consumer row count.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Each service's Dependents count equals its Consumer rows (both derived
	// from the same references; empty tables skip).
	{
		let Rows = S!(crate::Projection::Consumer::Read(Store) |> Default);

		let Services = S!(crate::Contract::Service::Read(Store) |> Default);

		if !Rows.is_empty() && !Services.is_empty() {
			let mut Counts:bbtree::unsync::BBTreeMap<String, usize> =
				bbtree::unsync::BBTreeMap::new();

			for Row in &Rows {
				*Counts.entry(Row.Service.clone()).or_default() += 1;
			}

			for Service in &Services {
				let Key = format!("{}@{}", Service.ID, Service.Module);

				let Count = Counts.get(&Key).copied().unwrap_or(0);

				if Service.Dependents != Count {
					Out.push(One(
						"Service_Dependents_Match_Consumers",
						&Key,
						"Error",
						&format!(
							"dependents={} but consumer rows={Count}",
							Service.Dependents
						),
					));
				}
			}
		}
	}

	Ok(Out)
}
