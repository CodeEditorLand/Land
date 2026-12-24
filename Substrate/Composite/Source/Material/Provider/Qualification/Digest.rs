//! # Composite::Material::Provider::Qualification::Digest: Qualification::Digest

use super::Struct as Qualification;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

impl Qualification {
	/// The qualification's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::Type {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}
