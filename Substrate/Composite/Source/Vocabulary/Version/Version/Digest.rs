//! # Composite::Vocabulary::Version::Version::Digest: Version::Digest

impl Version {

	/// The version's stable digest over its text form.
	pub fn Digest(&self) -> crate::Foundation::Seal::Digest::SealDigest {
		crate::Foundation::Seal::Digest_Of::Fn(&self.Text())
	}
}

use super::VersionVersion as Version;

use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
