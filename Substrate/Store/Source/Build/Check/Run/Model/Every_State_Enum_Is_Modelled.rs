//! # LibraryStore::Build::Check::Run::Model::Every_State_Enum_Is_Modelled: every state enum resolves to a StateFamily row
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: scans the pinned editor
//!   `src` TypeScript files for `const enum` names ending in State, Phase,
//!   Kind, Reason, Mode or Constants and reports an unmodelled `module:line` as
//!   `Every_State_Enum_Is_Modelled`.
//!
//! ## Limits
//!
//! - Skips `test/` paths; reads the pinned source only when it exists.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Every state enum resolves to a StateFamily row.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every const enum with a state-vocabulary suffix in the pinned source is
	// a StateFamily row at its module and line.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		if Vs.is_dir() {
			let Families = S!(crate::Lifecycle::StateFamily::Read(Store) |> Default);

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
					let Trim = Line.trim_start();

					let Rest = Trim
						.strip_prefix("export const enum ")
						.or_else(|| Trim.strip_prefix("const enum "));

					let Rest = S!(Let_Some(Rest, Rest, {
						continue;
					}));

					let Name:String = Rest
						.chars()
						.take_while(|Each| {
							Each.is_alphanumeric() || *Each == '_'
						})
						.collect();

					if ![
						"State",
						"Phase",
						"Kind",
						"Reason",
						"Mode",
						"Constants",
					]
					.iter()
					.any(|Suffix| Name.ends_with(Suffix))
					{
						continue;
					}

					let At = (Index + 1) as u32;

					if !Families.iter().any(|Each| {
						Each.Name == Name
							&& Each.Module == Relative
							&& Each.Line == At
					}) {
						Out.push(One(
							"Every_State_Enum_Is_Modelled",
							&format!("{}:{}", Relative, At),
							"Error",
							"state enum is not modelled: add a StateFamily \
							 row with this module and line",
						));
					}
				}
			}
		}
	}

	Ok(Out)
}
