//! # Composite::Vocabulary::Dialect::Dialect::Digest: Dialect::Digest

impl Dialect {

	/// The descriptor's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::DialectDialect as Dialect;

use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
