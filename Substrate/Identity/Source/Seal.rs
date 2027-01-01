//! # Identity::Seal: one domain, one separator, one digest
//!
//! ## Contract
//!
//! - `Fn<Each: Canonical::Value + ?Sized>(Profile, &Domain::Name::Type::Type,
//!   &Each) -> Digest::IdentityDigest`: seals the canonical bytes of one typed value
//!   under a typed domain namespace.
//! - `Bytes::Fn(Profile, &[u8], &str) -> Digest::IdentityDigest`: computes SHA-256 over
//!   the domain, the profile separator and the canonical bytes.
//! - `MUST` put exactly one separator byte between the domain and the canonical
//!   bytes.
//! - `MUST NOT` return a shortened digest or hash a digest of a digest.
//! - Refuses an untyped domain (mechanism: `Domain::Name::Type::Type`).
//!
//! ## Limits
//!
//! - Does not check that the domain matches the value's schema; callers build
//!   the namespace from `Domain::Name`.
//! - Does not choose the profile; the caller supplies it.
//!
//! Implementation detail: `Bytes::Fn` is used by `Fn` and `Profile::Contract`
//! alone.
//!
//! Schema index: this file holds `Seal::Fn` and declares `Bytes`.

pub(crate) mod Bytes;

/// The domain-separated digest of one sealed value.
pub fn Fn<Each: Canonical::Value + ?Sized>(
	Profile: Profile::IdentityProfile,

	Domain: &Domain::Name::Type::DomainNameType,

	Value: &Each,
) -> Digest::IdentityDigest {

	Bytes::Fn(
		Profile,

		Domain.Text().as_bytes(),

		&Canonical::Fn::Fn(Profile, Value),
	)
}

use super::{Canonical, Digest, Domain, Profile};
