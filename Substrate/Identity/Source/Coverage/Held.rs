//! # Identity::Coverage::Held: parse a carried digest
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<Digest::IdentityDigest, String>`: the digest one of
//!   the two variants that carry one states.
//!
//! ## Limits
//!
//! - Private to `Coverage`; delegates parsing to
//!   `Digest::IdentityDigest::Parse`.

/// The digest one of the two variants that carry one states.
pub(super) fn Fn(
	Text: &str,
) -> Result<super::super::Digest::IdentityDigest, String> {
	match super::super::Digest::IdentityDigest::Parse(Text) {
		Some(Each) => Ok(Each),

		None => {
			Err(format!("{Text:?} is not 64 lowercase hexadecimal characters"))
		},
	}
}
