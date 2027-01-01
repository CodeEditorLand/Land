//! # Composite::Material::Provider::Provider::Digest: Provider::Digest

impl Provider {

	/// The provider's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::ProviderProvider as Provider;

use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
