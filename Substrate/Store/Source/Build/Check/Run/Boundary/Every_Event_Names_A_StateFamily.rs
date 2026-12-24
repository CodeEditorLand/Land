//! # LibraryStore::Build::Check::Run::Boundary::Every_Event_Names_A_StateFamily: every event names a service, module and onDid/onWill member
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Event_Names_A_StateFamily` for an `Event` row with an empty service
//!   or module, or a name that is neither `onDid*` nor `onWill*`.
//!
//! ## Limits
//!
//! - Reads the `Event` rows only.

/// Every event names a service, module and onDid/onWill member.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every event names a service and a module, and is an onDid*/onWill*
	// member.
	for Each in S!(crate::Lifecycle::Event::Read(Store) |> Default) {
		let Named =
			Each.Name.starts_with("onDid") || Each.Name.starts_with("onWill");

		if Each.Service.is_empty() || Each.Module.is_empty() || !Named {
			Out.push(One(
				"Every_Event_Names_A_StateFamily",
				&format!("{}/{}", Each.Service, Each.Name),
				"Error",
				"event needs a service, a module and an onDid*/onWill* name",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
