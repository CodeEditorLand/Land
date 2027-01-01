//! # Identity::Configuration::Digest: the configuration digest
//!
//! ## Contract
//!
//! - `Fn(Schema, Profile, &Struct) -> Digest::IdentityDigest`: seal the
//!   configuration value under the `Configuration` question, the schema and the
//!   profile.
//! - `MUST` derive the namespace from `Domain::Name::Fn` with the
//!   `Configuration` question (mechanism: fixed call).
//! - Refuses a rendered summary: the digest is taken over the value (mechanism:
//!   `Seal::Fn(Profile, &Name, Configuration)`).
//! - Refuses the build key's domain: the question is `Configuration`
//!   (mechanism: `Domain::Question::DomainQuestion` argument).
//!
//! ## Limits
//!
//! - Does not compute the whole-build key; `Fingerprint` owns it.
//! - Does not spell a namespace of its own; `Domain::Name` owns the string.
//!
//! Because: sealing the value keeps the digest a function of the fields a
//! second language can read.
//!
//! Implementation detail: `Name` is used by `Fn` alone.

/// The configuration digest of one value.
pub fn Fn(
	Schema: Schema::IdentitySchema,

	Profile: Profile::IdentityProfile,

	Configuration: &super::IdentityConfigurationRow,
) -> Digest::IdentityDigest {
	let Name = Domain::Name::Fn(
		Domain::Question::DomainQuestion::Configuration,
		&Schema,
		Profile,
	);

	Seal::Fn(Profile, &Name, Configuration)
}

use super::super::{Digest, Domain, Profile, Schema, Seal};
