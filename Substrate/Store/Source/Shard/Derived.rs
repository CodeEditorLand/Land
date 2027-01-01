//! # LibraryStore::Shard::Derived: the derived-knowledge members of a shard
//!
//! ## Contract
//!
//! - `Pairs(<Store>) -> Result<Vec<(String, String)>, String>` returns one
//!   `Kind|Digest` pair per derived kind from its sealed
//!   `Metadata/derived/<Kind>/digest` row; an absent digest is the empty string
//!   so the shard digest is deterministic before a kind is published.
//! - The derived row digests themselves are written and verified by
//!   `Store::Derived`; this owner only folds them into the shard manifest.
//!
//! ## Limits
//!
//! - Reads metadata rows only; `Store::Derived::Audit`/`Read` own content
//!   verification of derived rows.

/// The `Kind|Digest` pairs of every derived kind from its sealed metadata row.
pub fn Pairs(Store: &Path) -> Result<Vec<(String, String)>, String> {
	let mut Pairs: Vec<(String, String)> = Vec::new();

	for Kind in crate::Derived::Kind::All() {
		let Key = format!("Metadata/derived/{}/digest", Kind.Name());

		let Digest =
			match crate::Foundation::Family::Read_Metadata::Fn(Store, &Key)? {
				Some(Bytes) => {
					crate::Foundation::Metadata::Decode(&Bytes)
						.ok()
						.and_then(|Each| {
							Each.get("Digest")
								.and_then(serde_json::Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_default()
				},

				None => String::new(),
			};

		Pairs.push((Kind.Name().to_string(), Digest));
	}

	Ok(Pairs)
}

use std::path::Path;
