//! # Composite::Material::Addresses: Addresses

/// The Division/Operation address of each material, in order.
pub fn Fn(Materials:&[Material]) -> Vec<String> {
	Materials.iter().filter_map(|Each| Each.Address()).collect()
}

use crate::{
	Material::Material::MaterialMaterial as Material,
	Vocabulary::Catalogue::{
		Division::CatalogueDivision as Division,
		Lookup::Address::Fn as Address,
	},
};
