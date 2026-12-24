//! # LibraryStore::Build::Check::Run::Boundary::Boundary_Matches_Derive: the Boundary table equals Boundary::Derive
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: compares the stored
//!   `Boundary` rows with `Boundary::Derive` and reports a stale or unknown row
//!   as `Boundary_Matches_Derive`.
//!
//! ## Limits
//!
//! - Compares the service, channels, proxies, schemas and holes fields.

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;

/// The Boundary table equals Boundary::Derive.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// The Boundary table equals a fresh derive from its source tables.
	{
		let Stored = S!(crate::Interface::Boundary::Read(Store) |> Default);

		let Derived = S!(crate::Interface::Boundary::Derive(Store) |> Default);

		for Each in &Derived {
			let Matched = Stored.iter().any(|One| {
				One.Service == Each.Service
					&& One.Channels == Each.Channels
					&& One.Proxies == Each.Proxies
					&& One.Schemas == Each.Schemas
					&& One.Holes == Each.Holes
			});

			if !Matched {
				Out.push(One(
					"Boundary_Matches_Derive",
					&Each.Service,
					"Error",
					"boundary row is stale: run Boundary::Write with \
					 Boundary::Derive",
				));
			}
		}

		for Each in &Stored {
			if !Derived.iter().any(|One| One.Service == Each.Service) {
				Out.push(One(
					"Boundary_Matches_Derive",
					&Each.Service,
					"Error",
					"boundary row names a service Boundary::Derive no longer \
					 produces",
				));
			}
		}
	}

	Ok(Out)
}
