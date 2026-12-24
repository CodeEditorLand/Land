//! # LibraryStore::Build::Check::Run::Model::Every_Extension_Point_Is_Modelled: every extension point resolves to an ExtensionPoint row
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: scans the pinned editor
//!   `src` TypeScript files for `extensionPoint: "..."` declarations and
//!   reports an unmodelled `module:line` as
//!   `Every_Extension_Point_Is_Modelled`.
//!
//! ## Limits
//!
//! - Skips `test/` paths; reads the pinned source only when it exists.

/// Every extension point resolves to an ExtensionPoint row.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every `extensionPoint: '...'` declaration in the pinned source is an
	// ExtensionPoint row at its module and line.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		if Vs.is_dir() {
			let Points = S!(crate::Interface::ExtensionPoint::Read(Store) |> Default);

			let Files = ::Hosted::Walk::FilesAny::Fn(&Vs, &["ts"]);

			for File in Files {
				let Relative = Spatial::Path::Relative_Or::Fn(&Vs, &File);

				if Relative.contains("/test/") || Relative.starts_with("test/")
				{
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&File) else {
					continue;
				};

				for (Index, Line) in Text.lines().enumerate() {
					let At = S!(Let_Some(Line.find("extensionPoint:"), At, {
						continue;
					}));

					let After = &Line[At + "extensionPoint:".len()..];

					let First = S!(Let_Some(After.find('"'), First, {
						continue;
					}));

					let Rest = &After[First + 1..];

					let Last = S!(Let_Some(Rest.find('"'), Last, {
						continue;
					}));

					let ID = &Rest[..Last];

					if ID.is_empty() {
						continue;
					}

					let Line_No = (Index + 1) as u32;

					if !Points.iter().any(|Each| {
						Each.ID == ID
							&& Each.Module == Relative
							&& Each.Line == Some(Line_No)
					}) {
						Out.push(One(
							"Every_Extension_Point_Is_Modelled",
							&format!("{}:{}", Relative, Line_No),
							"Error",
							"extension point is not modelled: add an \
							 ExtensionPoint row with this module and line",
						));
					}
				}
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
