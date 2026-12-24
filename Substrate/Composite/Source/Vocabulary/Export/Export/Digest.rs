//! # Composite::Vocabulary::Export::Export::Digest: Export::Digest

impl Export {
	/// The declaration's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::Type {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::Struct as Export;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;
