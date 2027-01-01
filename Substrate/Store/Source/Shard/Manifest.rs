//! # LibraryStore::Shard::Manifest: one shard's sealed manifest row
//!
//! ## Contract
//!
//! - `ShardManifest` is the typed manifest stored at `Metadata/shard/<Name>`:
//!   `Schema` (`Land.Store.Shard/1`), `Scope` (`global`), `Shard`, `Digest` and
//!   the `Families` count.
//! - `Key::Fn` is the one metadata key builder; `Read::Fn` reads and decodes
//!   the manifest through the active transaction, active read scope or a
//!   read-only snapshot and refuses a row without a digest.
//!
//! ## Limits
//!
//! - Manifest metadata is the store's existing JSON metadata convention; row
//!   data stays in the typed family tables.

/// One shard's sealed manifest row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardManifest {
	pub Shard: String,

	pub Digest: String,

	pub Families: usize,

	pub Schema: String,
}

pub mod Key;

pub mod Read;
