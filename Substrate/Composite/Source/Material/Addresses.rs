//! # Composite::Material::Addresses: Addresses

use crate::Material::Material::Struct as Material;
use crate::Vocabulary::Catalogue::Division::Enum as Division;
use crate::Vocabulary::Catalogue::Lookup::Address::Fn as Address;

/// The Division/Operation address of each material, in order.
pub fn Fn(Materials:&[Material]) -> Vec<String> {
	Materials.iter().filter_map(|Each| Each.Address()).collect()
}
