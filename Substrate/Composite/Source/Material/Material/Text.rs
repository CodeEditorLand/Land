//! # Composite::Material::Material::Text: Material::Text

/// The material's single-line text form.
pub fn Fn(Material:&super::Struct) -> String {

	format!(
		"{}|{}|{}|{}|{}",

		Material.Body.Name,

		Material.Body.Division.Name(),

		Material.Body.Operation,

		Material.Body.Input,

		Material.Body.Output
	)
}
