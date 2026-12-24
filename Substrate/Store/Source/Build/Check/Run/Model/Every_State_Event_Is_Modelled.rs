//! # LibraryStore::Build::Check::Run::Model::Every_State_Event_Is_Modelled: every Event row matches its source line
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_State_Event_Is_Modelled` when an `Event` row's module, line or name
//!   does not match the pinned source at that line.
//!
//! ## Limits
//!
//! - Reads each named module once and caches its lines.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Every Event row matches its source line.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every Event row still names a real `onDid*` member at its module and line
	// in the pinned source.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		let mut Cache:std::collections::HashMap<String, Vec<String>> =
			std::collections::HashMap::new();

		for Each in S!(crate::Lifecycle::Event::Read(Store) |> Default) {
			let Lines = Cache.entry(Each.Module.clone()).or_insert_with(|| {
				S!(std::fs::read_to_string(Vs.join(&Each.Module))
					.map(|Text| {
						Text.lines().map(|Line| Line.to_string()).collect()
					})
					|> Default)
			});

			let Index = Each.Line.saturating_sub(1) as usize;

			let Found =
				Lines.get(Index).is_some_and(|Line| Line.contains(&Each.Name));

			if !Found {
				Out.push(One(
					"Every_State_Event_Is_Modelled",
					&format!("{}:{}#{}", Each.Module, Each.Line, Each.Name),
					"Error",
					"event row does not match the source at its module and \
					 line",
				));
			}
		}
	}

	Ok(Out)
}
