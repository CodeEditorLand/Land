//! # Composite::Material::Addresses: Addresses

/// The Division/Operation address of each material, in order.
pub fn Fn(Materials:&[super::Material::Struct]) -> Vec<String> {

	Materials
		.iter()
		.filter_map(|Each| super::Material::Address::Fn(Each))
		.collect()
}

use crate::Vocabulary::Catalogue::{
	Division::CatalogueDivision as Division,
	Lookup::Address::Fn as Address,
};
