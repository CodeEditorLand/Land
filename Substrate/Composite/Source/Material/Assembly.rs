//! # Composite::Material::Assembly: Assembly

use crate::Material::Material::Struct as Material;

/// A named assembly of materials and other assemblies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// The assembly's name.
	pub Name:String,

	/// Material names in this assembly.
	pub Materials:Vec<String>,

	/// Assembly names this assembly composes.
	pub Assemblies:Vec<String>,

	/// Keys this assembly requires from a provider.
	pub Requires:Vec<String>,

	/// Keys this assembly provides.
	pub Provides:Vec<String>,
}

pub mod Check;

pub mod Digest;

pub mod From_Materials;

pub mod Is_Empty;

pub mod Material;

pub mod Nested;

pub mod New;

pub mod Normalise;

pub mod Parse;

pub mod Provide;

pub mod Require;

pub mod Text;
