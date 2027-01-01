//! # Composite::Material::Assembly::Digest: Assembly::Digest

impl Assembly {

	/// The assembly's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Normalise().Text())
	}
}

use super::MaterialAssembly as Assembly;

use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
