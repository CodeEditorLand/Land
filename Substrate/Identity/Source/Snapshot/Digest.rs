//! # Identity::Snapshot::Digest: the revision digest
//!
//! ## Contract
//!
//! - `Fn(Schema::IdentitySchema, Profile::IdentityProfile, &super::Struct) ->
//!   Digest::IdentityDigest`: seals one snapshot's package-scoped `Tree` under
//!   the `Revision` question, the given schema and profile.
//! - `MUST NOT` take the digest under the build key's domain.
//! - `MUST` derive the domain name from `Domain::Name` so a schema-2 digest
//!   names its profile.
//! - `MUST` exclude the `Reference` and `Commit` provenance fields: an
//!   unrelated-package commit moves them without moving the revision identity.
//!
//! ## Limits
//!
//! - Does not validate snapshot contents or recompute them from a commit.
//! - Does not choose the profile or schema; the caller supplies both.

/// The revision digest of one snapshot.
pub fn Fn(
	Schema: Schema::IdentitySchema,

	Profile: Profile::IdentityProfile,

	Snapshot: &super::IdentitySnapshotRow,
) -> Digest::IdentityDigest {
	let Name = Domain::Name::Fn(
		Domain::Question::DomainQuestion::Revision,
		&Schema,
		Profile,
	);

	Seal::Fn(Profile, &Name, &Snapshot.Tree)
}

use super::super::{Digest, Domain, Profile, Schema, Seal};
