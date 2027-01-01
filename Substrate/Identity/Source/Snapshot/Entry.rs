//! # Identity::Snapshot::Entry: one path and the bytes it holds
//!
//! ## Contract
//!
//! - `SnapshotEntryRow` records one package-relative `Path` with `/` separators
//!   and the `Digest` of its working-tree bytes, or `None` when the path is
//!   absent.
//! - `MUST` distinguish an absent path (`None`) from an empty file (the digest
//!   of no bytes).
//! - `MUST NOT` carry a modification time, absolute path or directory.
//!
//! ## Limits
//!
//! - Does not enforce path relativity, separator form, or that the entry is a
//!   file; `Snapshot::Fn` constructs entries from git status.
//! - Does not hash bytes itself; the digest is supplied by the producer.

/// One path in the working tree, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotEntryRow {
	/// The path, relative to the package root, with `/` separators.
	pub Path: String,

	/// The digest of the working-tree bytes, or `None` when the path is
	/// absent.
	pub Digest: Option<super::super::Digest::IdentityDigest>,
}

// Carrier subject Kind for one snapshot entry row.
Carrier::Define_Container_Kind!(
	EntryKind,
	"IdentitySnapshotEntry",
	SnapshotEntryRow
);

/// Canonical Container row carrying one snapshot entry row as its Body.
pub type EntryContainer = Carrier::Container<EntryKind>;

/// Canonical Item-role alias for one snapshot entry row Container row.
pub type EntryNotice = Carrier::Notice<EntryKind>;

impl SnapshotEntryRow {
	/// Wraps one snapshot entry row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> EntryContainer {
		EntryContainer::From_Body(NoticeID.into(), self.clone())
	}
}

use serde::{Deserialize, Serialize};
