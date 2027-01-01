//! # Composite::Material::Material::New: Material::New

/// Build one material Container row.
pub fn Fn(
	Name: &str,

	Division: Division,

	Operation: &str,

	Input: &str,

	Output: &str,
) -> super::Struct {
	let mut Row = super::MaterialKind::Row_Of(
		Name.to_string(),
		super::Body {
			Name: Name.to_string(),

			Division,

			Operation: Operation.to_string(),

			Input: Input.to_string(),

			Output: Output.to_string(),
		},
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Composite::Material"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
