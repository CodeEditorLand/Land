//! # Composite::Material::Provider::Qualification::Digest: Qualification::Digest

impl Qualification {

	/// The qualification's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::ProviderQualification as Qualification;

use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
