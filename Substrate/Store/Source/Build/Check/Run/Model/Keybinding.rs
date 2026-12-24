//! # LibraryStore::Build::Check::Run::Model::Keybinding: keybinding and menu rows name real source lines
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Keybinding_Is_Modelled` and `Every_Menu_Is_Modelled` for a row
//!   whose module or line is absent from the pinned source.
//! - `MUST` cache each module's line count once (mechanism: `BBTreeMap`).
//!
//! ## Limits
//!
//! - Line ranges only; it does not check the binding's command or keys.

/// Keybinding and menu rows name real source lines.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every Keybinding and Menu row names a module in the pinned source and a
	// line within that file.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		if Vs.is_dir() {
			let mut Lines:BBTreeMap<String, usize> = BBTreeMap::new();

			let mut Lines_Of = |Module:&str| -> Option<usize> {
				if let Some(Count) = Lines.get(Module) {
					return Some(*Count);
				}

				let At = Vs.join(Module);

				let Count = std::fs::read_to_string(&At)
					.ok()
					.map(|Text| Text.lines().count());

				Lines.insert(Module.to_string(), Count.unwrap_or(0));

				Count
			};

			for Each in S!(crate::Inventory::Keybinding::Read(Store) |> Default) {
				let Line = Each.Line.unwrap_or(0) as usize;

				let In_Range = S!(Or_Map(
					Lines_Of(&Each.Module),
					|Count| Line >= 1 && Line <= Count,
					false
				));

				if !In_Range {
					Out.push(One(
						"Every_Keybinding_Is_Modelled",
						&format!("{}:{}", Each.Module, Line),
						"Error",
						"keybinding row names a module or line absent from \
						 the pinned source",
					));
				}
			}

			for Each in S!(crate::Inventory::Menu::Read(Store) |> Default) {
				let Line = Each.Line.unwrap_or(0) as usize;

				let In_Range = S!(Or_Map(
					Lines_Of(&Each.Module),
					|Count| Line >= 1 && Line <= Count,
					false
				));

				if !In_Range {
					Out.push(One(
						"Every_Menu_Is_Modelled",
						&format!("{}:{}", Each.Module, Line),
						"Error",
						"menu row names a module or line absent from the \
						 pinned source",
					));
				}
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
