//! # Identity::Snapshot::Tree: the package-scoped semantic source tree
//!
//! ## Contract
//!
//! - `Struct`: every semantic package file at `HEAD`, overlaid with the
//!   working-tree changes inside the inventory's semantic entries, sorted by
//!   package-relative path, each carrying the content SHA-256 of its bytes.
//! - `MUST` be package-scoped: only files below the package root and inside
//!   the inventory's semantic entries enter the tree; the repository commit
//!   hash, the reference name and files of other packages never enter it.
//! - `MUST` hash file content only; modification time, size and index state
//!   never enter a tree entry.
//! - `MUST` keep the same semantic entries the inventory watches, so the
//!   hashed list and the watched list stay one list.
//!
//! ## Limits
//!
//! - Git submodule (commit) entries are not regular blobs and do not enter the
//!   tree.
//! - The tree is a value; reading it from the repository belongs to
//!   `Snapshot::Read`.

/// The package-scoped semantic source tree the revision digest seals.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct SnapshotTree {
	/// Every semantic package file with its content digest, sorted by path.
	pub Entries:Vec<super::Entry::SnapshotEntryRow>,
}

pub mod ImplCanonicalValue;

pub mod ImplSealed;
