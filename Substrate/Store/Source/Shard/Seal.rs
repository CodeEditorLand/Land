//! # LibraryStore::Shard::Seal: publish one shard's manifest row
//!
//! ## Contract
//!
//! - `Schema` is the manifest schema tag `Land.Store.Shard/1`.
//! - `Fn(<Store>, <Shard>) -> Result<bool, String>` computes the shard digest
//!   from each member family's canonical table digest streamed in key order
//!   (the same digest `Verify` recomputes), so a stale projection digest never
//!   leaks into a shard manifest; it writes `Metadata/shard/<Name>` only when
//!   the encoded row differs and returns whether it wrote.
//! - Inside an active transaction the seal joins it, so the manifest commits
//!   atomically with the rows it describes; outside one it opens its own.
//! - `All::Fn` seals every shard in one transaction and returns how many
//!   manifests changed; a store already sealed is unchanged.
//!
//! ## Limits
//!
//! - Sealing streams every member table of the shard; a shard whose tables are
//!   unchanged still pays one hash pass to prove its manifest is current.

/// Schema tag of a shard manifest row.
pub const Schema: &str = "Land.Store.Shard/1";

/// Seal one shard's manifest row from its families' canonical digests.
pub fn Fn(
	Store: &Path,

	Shard: super::Enum::StoreShardEnum,
) -> Result<bool, String> {
	let Pairs: Vec<(String, String)> =
		if Shard == super::Enum::StoreShardEnum::Derived {
			super::Derived::Pairs(Store)?
		} else {
			let Members = super::Family::Fn(Shard);

			let mut Pairs: Vec<(String, String)> =
				Vec::with_capacity(Members.len());

			for Member in &Members {
				// The table digest is authoritative: a family table written
				// through the encoded-row path (`Rail::Write_Touches`,
				// diagnostics) keeps no current projection digest, so the seal
				// streams the table itself.
				let Digest = crate::Foundation::Family::Table_Digest::Fn(
					Store,
					&Member.Name(),
				)?;

				Pairs.push((
					Member.Name().to_string(),
					super::Digest::Canonical(&Digest),
				));
			}

			Pairs
		};

	let Digest = crate::Foundation::Family::Set_Digest::Fn(
		&Pairs,
		|Each| Each.0.as_str(),
		|Each| Each.1.as_str(),
	);

	let Key = super::Manifest::Key::Fn(Shard);

	let Value = serde_json::json!({
		"Digest": Digest,

		"Families": super::Member::Count(Shard),

		"Schema": Schema,

		"Scope": "global",

		"Shard": Shard.Name(),
	});

	let Bytes =
		crate::Foundation::Metadata::Encode(&Key, &Value).map_err(|Why| {
			format!("encode shard manifest `{}`: {Why}", Shard.Name())
		})?;

	if let Some(Existing) =
		crate::Foundation::Family::Read_Metadata::Fn(Store, &Key)?
	{
		if Existing == Bytes {
			return Ok(false);
		}
	}

	crate::Foundation::Family::Write_Metadata::Fn(Store, &Key, &Value)?;

	Ok(true)
}

pub mod All;

use std::path::Path;
