//! # Identity::Coverage::Digest: the digest behind a coverage
//!
//! ## Contract
//!
//! - `Enum::Digest(&self) -> Option<&Digest::Type>`: the digest for `Complete`
//!   and `Partial`, `None` otherwise.
//!
//! ## Limits
//!
//! - Reads the variant payload only.

impl Enum {

	/// The digest behind this domain, or none when it established nothing.
	pub fn Digest(&self) -> Option<&super::super::Digest::Type> {
		match self {
			Enum::Complete(Each) | Enum::Partial(Each) => Some(Each),

			Enum::Unresolved | Enum::NotApplicable => None,
		}
	}
}

use super::Enum;
