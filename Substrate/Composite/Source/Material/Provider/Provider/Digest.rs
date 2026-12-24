//! # Composite::Material::Provider::Provider::Digest: Provider::Digest

use super::Struct as Provider;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

impl Provider {
	/// The provider's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::Type {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}
