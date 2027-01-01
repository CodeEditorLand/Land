//! # Identity::Fingerprint: the one digest that names a build
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Digest::IdentityDigest`: the build key of one record under
//!   the `Declared` profile, delegating to `Under::Fn`.
//! - `Under::Fn(Profile, &Struct) -> Digest::IdentityDigest`: the build key
//!   under a stated profile, sealing the whole record under the `Build`
//!   question.
//! - `MUST` derive the namespace from `Domain::Name::Fn` with the `Build`
//!   question, the record's schema and the profile (mechanism: fixed call).
//! - Refuses a short digest, a digest of a digest, a per-domain recomputation
//!   and a naming input (mechanism: `Digest::IdentityDigest` return; input is
//!   only the record).
//!
//! ## Limits
//!
//! - Does not recompute domain digests; they arrive already taken.
//! - Does not accept a profile in `Fn`; `Under::Fn` states another.
//! - Does not include `Edition`, `Evaluation`, `Target` or `ArtifactRole`; they
//!   are projections.
//!
//! Because: the build key is the only identity a cache or another Element
//! may address this build by, and sealing the record keeps it independent of
//! a rendered name.
//!
//! Cohesive mechanism: `Under::Fn` is the one definition of the key; `Fn`
//! delegates to it under the `Declared` profile.

pub mod Under {
	//! # Identity::Fingerprint::Under: the build key under a stated profile
	//!
	//! ## Contract
	//!
	//! - `Fn(Profile:Profile::IdentityProfile, Identity:&super::super::Struct)
	//!   -> Digest::IdentityDigest`: seal the whole record under the stated
	//!   profile, with the domain namespace derived from the record's schema
	//!   and profile.
	//! - `MUST` derive the namespace from `Domain::Name::Fn(Build, &Schema,
	//!   Profile)` (mechanism: fixed call).
	//! - Refuses a profile without a schema, a domain of its own and a
	//!   re-hashed domain (mechanism: record schema, `Domain::Name::Fn` and
	//!   `Seal::Fn`).
	//!
	//! ## Limits
	//!
	//! - Does not choose a profile; the caller supplies it.
	//! - Does not recompute domain digests; the key is taken over the record
	//!   once.
	//!
	//! Because: a record may be sealed under either published profile, and
	//! the namespace `Land.Identity.Build.v<Schema>.<Profile>` keeps the two
	//! answers distinguishable.
	//!
	//! Implementation detail: `Name` is used by `Fn` alone.

	/// The full build key of one record, under one profile.
	pub fn Fn(
		Profile: Profile::IdentityProfile,

		Identity: &super::super::IdentityIdentity,
	) -> Digest::IdentityDigest {
		let Name = Domain::Name::Fn(
			Domain::Question::DomainQuestion::Build,
			&Identity.Schema,
			Profile,
		);

		Seal::Fn(Profile, &Name, Identity)
	}

	use super::super::{Digest, Domain, Profile, Seal};
}

/// The full build key of one record, under the `Declared` profile.
pub fn Fn(Identity: &super::IdentityIdentity) -> Digest::IdentityDigest {
	Under::Fn(Profile::IdentityProfile::Declared, Identity)
}

use super::{Digest, Profile};
