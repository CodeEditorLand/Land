//! # LibraryStore::Build::Model::Check: render one projection from record values and a plan

/// Render one projection from record values and a plan.
pub fn Fn(
	Element: &str,

	Title: &str,

	File: &str,

	ElementDir: &Path,

	_Revision: &str,

	Expected: &str,
) -> Projection_Requirement::Type {
	let Subject = format!("Element/{Element}/Model/{File}");

	let Digest = Projective::File::Digest_Of::Fn(Expected);

	let Status = match Projective::File::Gate::Fn(ElementDir, File, Expected) {
		Ok(()) => "Satisfied",

		Err(_) => "Open",
	};

	Projection_Requirement::Type {
		Element: Element.to_string(),

		Expected: Digest,

		Gate: String::from("Model::Gate"),

		ID: format!("{Title}.Projection_Current"),

		Predicate: String::from("Projection_Current"),

		Source: format!("plan:{Element}:{Title}"),

		Status: String::from(Status),

		Subject,
	}
}

use super::{Projection_Requirement, *};
