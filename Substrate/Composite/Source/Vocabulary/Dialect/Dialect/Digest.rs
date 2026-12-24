//! # Composite::Vocabulary::Dialect::Dialect::Digest: Dialect::Digest

use super::Struct as Dialect;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

impl Dialect {
	/// The descriptor's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::Type {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}
