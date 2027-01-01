//! # LibraryStore::Shard::Digest: the canonical content digest of one shard
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Shard>) -> Result<String, String>` hashes the sorted
//!   `Member|Digest` lines of every member of the shard with SHA-256; a domain
//!   shard's members are its family tables and each digest is the canonical
//!   table digest streamed in key order; the `Derived` shard's members are the
//!   derived kinds and each digest is the kind's sealed row digest.
//! - An absent table and an empty table contribute the same digest
//!   (`Canonical`), so a shard sealed inside a write transaction and verified
//!   from a read snapshot agree before and after a table exists.
//!
//! ## Limits
//!
//! - Reads every family table of the shard once; callers that need many shard
//!   digests hold a shared read scope (`Family::Snapshot::Read_Scope`).

/// The canonical content digest of one shard.
pub fn Fn(
	Store: &Path,

	Shard: super::Enum::StoreShardEnum,
) -> Result<String, String> {
	let Pairs = Members(Store, Shard)?;

	Ok(crate::Foundation::Family::Set_Digest::Fn(
		&Pairs,
		|Each| Each.0.as_str(),
		|Each| Each.1.as_str(),
	))
}

/// The sorted `(member, digest)` pairs of one shard: family table digests
/// normalized through `Canonical` for a domain shard, the sealed derived-kind
/// digests for `Derived`. Shared by `Digest::Fn`, `Seal::Fn` and
/// `Shard::Merkle` so membership and member digests have one source.
pub(super) fn Members(
	Store: &Path,

	Shard: super::Enum::StoreShardEnum,
) -> Result<Vec<(String, String)>, String> {
	let Pairs: Vec<(String, String)> =
		if Shard == super::Enum::StoreShardEnum::Derived {
			super::Derived::Pairs(Store)?
		} else {
			let Members = super::Family::Fn(Shard);

			let mut Pairs: Vec<(String, String)> =
				Vec::with_capacity(Members.len());

			for Member in &Members {
				let Digest = crate::Foundation::Family::Table_Digest::Fn(
					Store,
					&Member.Name(),
				)?;

				Pairs.push((Member.Name().to_string(), Canonical(&Digest)));
			}

			Pairs
		};

	Ok(Pairs)
}

/// Normalize an absent-table digest to the digest of an empty row set so the
/// sealed and verified shard digests agree before and after a table exists.
pub(super) fn Canonical(Digest: &str) -> String {
	if Digest.is_empty() {
		Hosted::Digest::Bytes::Fn(b"")
	} else {
		Digest.to_string()
	}
}

use std::path::Path;
