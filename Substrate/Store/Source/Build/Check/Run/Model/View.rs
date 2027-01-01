//! # LibraryStore::Build::Check::Run::Model::View: views read only family tables and name their projection
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_View_Reads_A_Family` for a view read naming no family, and
//!   `Every_Projection_Matches_A_View` for a `Store/<Title>` view whose output
//!   is not `<Title>.md` of a projected family.
//!
//! ## Limits
//!
//! - Reads the `View` rows and the declared families only.

/// Views read only family tables and name their projection.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Views read only tables families own: a declared read naming an unknown
	// table would make `View::Refresh` fail at run time.
	let Known_Families:Vec<String> = crate::Foundation::Family::All::Fn()
		.iter()
		.map(|Each| Each.Name())
		.collect();

	// Views derived from public families name their projection consistently:
	// `ID` `Store/<Title>` and `Output` `<Title>.md` for a family that
	// declares a projection.
	let Projected:Vec<String> = crate::Foundation::Family::Public::Fn()
		.iter()
		.filter(|Each| Each.Projection().is_some())
		.map(|Each| Each.Title())
		.collect();

	for Each in S!(crate::Projection::View::Read(Store) |> Default) {
		for Read in &Each.Reads {
			if !Known_Families.iter().any(|Name| Name == Read) {
				Out.push(One(
					"Every_View_Reads_A_Family",

					&Each.ID,

					"Error",

					&format!(
						"view `{}` reads `{Read}`, which no family owns",

						Each.ID
					),
				));
			}
		}

		if let Some(Title) = Each.ID.strip_prefix("Store/") {
			if !Projected.iter().any(|Each| Each == Title)

				|| Each.Output != format!("{Title}.md")

			{
				Out.push(One(
					"Every_Projection_Matches_A_View",

					&Each.ID,

					"Error",

					&format!(
						"view `{}` outputs `{}` but no projected family \
						 `{Title}` matches",
						Each.ID, Each.Output
					),
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
