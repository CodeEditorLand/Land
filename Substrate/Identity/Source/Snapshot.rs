//! # Identity::Snapshot: which source, exactly
//!
//! ## Contract
//!
//! - `IdentitySnapshotRow` records the `HEAD` reference and the commit it
//!   resolves to (empty when unborn) as provenance, every changed `Entry`
//!   sorted by `Path`, and the package-scoped semantic `Tree` the revision
//!   digest seals.
//! - `Read::Fn(&super::Inventory::IdentityInventory) ->
//!   super::Error::Result::ErrorResultType<Struct>`: opens the inventory's
//!   repository, reads every semantic package file from the `HEAD` tree,
//!   overlays the working-tree status entries that strip to the package, and
//!   hashes file content.
//! - `MUST` record only package-relative paths and content byte digests; `MUST
//!   NOT` record a modification time, size or which side of the index a change
//!   was on.
//! - `MUST` keep the revision digest package-scoped: `Digest::Fn` seals `Tree`
//!   only, so an unrelated-package commit or reference move changes the
//!   provenance fields but not the revision identity.
//! - `MUST` record only semantic entries inside the inventory's semantic
//!   entries (the same list the build script watches), so documentation, tests
//!   and generated/cache trees never move the revision identity.
//! - `MUST` skip ignored files, paths outside the package, and entries whose
//!   relative path is empty.
//! - Refuses an inventory with no repository, a bare repository, a package
//!   outside the work tree, or an unreadable status (mechanism: `Result`).
//! - Refuses an absent file as `Digest: None` (mechanism: `Option`), and
//!   reports other IO failures (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not include ignored files or files outside the package.
//! - Does not update the index; status is read with `update_index(false)`.
//! - Reads the package's semantic blobs from the `HEAD` tree to hash their
//!   content; it does not read commit history or other packages' files.
//! - A repository with no commit yields `Reference = "HEAD"` and `Commit = ""`.
//!
//! Because: a commit alone does not identify a dirty working tree.
//!
//! Implementation detail: `Status` and `File` are used by `Fn` alone.
//!
//! Cohesive mechanism: `IdentitySnapshotRow` and `Fn` are the snapshot value
//! and its reader.
//!
//! Schema index: this file holds `Snapshot::IdentitySnapshotRow` and declares
//! its children.

pub mod Digest;

pub mod Entry;

mod File;

pub mod ImplCanonicalValue;

pub mod ImplSealed;

pub mod Read;

mod Status;

pub mod Tree;

/// The source of one build, as a value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IdentitySnapshotRow {
	/// The reference `HEAD` names, or `HEAD` itself when it is detached.
	pub Reference: String,

	/// The commit the reference resolves to, or the empty string when unborn.
	pub Commit: String,

	/// Every status entry that strips to the package, sorted by path.
	pub Changed: Vec<Entry::SnapshotEntryRow>,

	/// The package-scoped semantic source tree at `HEAD` overlaid with the
	/// working-tree changes; the revision digest is taken over this value and
	/// never over `Reference`, `Commit` or another package's files.
	#[serde(default)]
	pub Tree: Tree::SnapshotTree,
}

// Carrier subject Kind for one source snapshot row.
Carrier::Define_Container_Kind!(
	SnapshotKind,
	"IdentitySnapshot",
	IdentitySnapshotRow
);

/// Canonical Container row carrying one source snapshot row as its Body.
pub type SnapshotContainer = Carrier::Container<SnapshotKind>;

/// Canonical Item-role alias for one source snapshot row Container row.
pub type SnapshotNotice = Carrier::Notice<SnapshotKind>;

impl IdentitySnapshotRow {
	/// Wraps one source snapshot row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> SnapshotContainer {
		SnapshotContainer::From_Body(NoticeID.into(), self.clone())
	}
}
