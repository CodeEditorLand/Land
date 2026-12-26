//! # Identity::Seal::Bytes: the domain-separated digest of recorded bytes
//!
//! ## Contract
//!
//! - `Fn(Profile, &[u8], &str) -> Digest::Type`: computes SHA-256 over the
//!   domain, the profile separator and the canonical bytes.
//!
//! ## Limits
//!
//! - Crate-private; used by `Seal::Fn` and `Profile::Contract` alone.

/// The domain-separated digest of a recorded foreign domain and canonical text.
pub(crate) fn Fn(
	Profile:Profile::Enum,

	Domain:&[u8],

	Canonical:&str,
) -> Digest::Type {

	let mut Preimage = Vec::with_capacity(Domain.len() + 1 + Canonical.len());

	Preimage.extend_from_slice(Domain);

	Preimage.push(Profile.Separator());

	Preimage.extend_from_slice(Canonical.as_bytes());

	Digest::Type::Fn(&Preimage)
}

use super::super::{Digest, Profile};
