//! # Composite::Material::Material::Digest: Material::Digest

impl Material {
	/// The material's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::MaterialMaterial as Material;
use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
