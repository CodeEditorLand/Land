//! # LibraryStore::Build::Model::Diagnostics: render the Diagnostics projection

/// Render the Diagnostics projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Build::Check::Diagnostic::CheckDiagnostic],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Check.clone(),
				Each.Subject.clone(),
				Each.Severity.clone(),
				Each.Message.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Diagnostics",
		Revision,
		&["Check", "Subject", "Severity", "Message"],
		&Table,
	)
}

use super::*;
