//! # Composite::Material::Material::Check: Material::Check

/// Check that the material names an operation and both kinds.
pub fn Fn(Material:&super::Struct) -> Result<(), String> {

	super::Validate_Material(&Material.Body)
}
