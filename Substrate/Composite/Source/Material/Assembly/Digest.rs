//! # Composite::Material::Assembly::Digest: Assembly::Digest

use super::Struct as Assembly;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

impl Assembly {
	/// The assembly's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::Type {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Normalise().Text())
	}
}
