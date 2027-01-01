//! # Identity::Coverage::Digest: the digest behind a coverage
//!
//! ## Contract
//!
//! - `Enum::Digest(&self) -> Option<&Digest::IdentityDigest>`: the digest for
//!   `Complete` and `Partial`, `None` otherwise.
//!
//! ## Limits
//!
//! - Reads the variant payload only.

impl IdentityCoverageEnum {
	/// The digest behind this domain, or none when it established nothing.
	pub fn Digest(&self) -> Option<&super::super::Digest::IdentityDigest> {
		match self {
			IdentityCoverageEnum::Complete(Each)
			| IdentityCoverageEnum::Partial(Each) => Some(Each),

			IdentityCoverageEnum::Unresolved
			| IdentityCoverageEnum::NotApplicable => None,
		}
	}
}

use super::IdentityCoverageEnum;
