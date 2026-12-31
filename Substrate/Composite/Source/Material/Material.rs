//! # Composite::Material::Material: Material

/// A pure material: one named operation with its typed input and output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialMaterial {
	/// The material's name.
	pub Name:String,

	/// The Division that owns it.
	pub Division:crate::Vocabulary::Catalogue::Division::CatalogueDivision,

	/// The Operation within the Division.
	pub Operation:String,

	/// The input kind.
	pub Input:String,

	/// The output kind.
	pub Output:String,
}

pub mod Address;

pub mod Check;

pub mod Digest;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
