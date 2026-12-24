//! # Composite::Material::Provider::Provider: Provider

/// A qualified concrete implementation of one Operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// The provider's unique name.
	pub Name:String,

	/// The `Division/Operation` address it implements.
	pub Operation:String,

	/// The concrete implementation (type, crate or provider path).
	pub Implementation:String,

	/// The evidence that admitted the implementation for this operation.
	pub Qualification:Qualification,
}

pub mod Check;

pub mod Digest;

pub mod Is_Qualified;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Material::Provider::Qualification::Struct as Qualification;
use crate::Vocabulary::Catalogue::Division::Enum as Division;
