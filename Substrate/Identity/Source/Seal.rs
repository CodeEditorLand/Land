//! # Identity::Seal: one domain, one separator, one digest
//!
//! ## Contract
//!
//! - `Fn<Each: Canonical::Value + ?Sized>(Profile, &Domain::Name::Type, &Each)
//!   -> Digest::Type`: seals the canonical bytes of one typed value under a
//!   typed domain namespace.
//! - `Bytes(Profile, &[u8], &str) -> Digest::Type`: computes SHA-256 over the
//!   domain, the profile separator and the canonical bytes.
//! - `MUST` put exactly one separator byte between the domain and the canonical
//!   bytes.
//! - `MUST NOT` return a shortened digest or hash a digest of a digest.
//! - Refuses an untyped domain (mechanism: `Domain::Name::Type`).
//!
//! ## Limits
//!
//! - Does not check that the domain matches the value's schema; callers build
//!   the namespace from `Domain::Name`.
//! - Does not choose the profile; the caller supplies it.
//!
//! Implementation detail: `Bytes` is used by `Fn` and `Profile::Contract`
//! alone.

use super::{Canonical, Digest, Domain, Profile};

/// The domain-separated digest of one sealed value.
pub fn Fn<Each:Canonical::Value + ?Sized>(
	Profile:Profile::Enum,

	Domain:&Domain::Name::Type,

	Value:&Each,
) -> Digest::Type {

	Bytes(Profile, Domain.Text().as_bytes(), &Canonical::Fn(Profile, Value))
}

/// The domain-separated digest of a recorded foreign domain and canonical text.
pub(crate) fn Bytes(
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
