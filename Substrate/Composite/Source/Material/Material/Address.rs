//! # Composite::Material::Material::Address: Material::Address

/// The material's `Division/Operation` address, when the Operation belongs
/// to the Division.
pub fn Fn(Material:&super::Struct) -> Option<String> {

	crate::Vocabulary::Catalogue::Lookup::Address::Fn(
		Material.Body.Division,

		&Material.Body.Operation,
	)
}
