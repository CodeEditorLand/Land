//! # Identity::Inventory: the inputs a build declares it read
//!
//! ## Contract
//!
//! - `IdentityInventory`: the package and repository, package-relative files
//!   and directories, declared environment names with their class, repository
//!   revision references (`HEAD`, `refs`, `packed-refs`; never the volatile
//!   `.git/index`), the absolute lockfile and recorded absent paths.
//! - `Read::Fn(&Path) -> Error::Result::ErrorResultType<Struct>`: read the
//!   package root, skip git-ignored entries, probe the nearest lockfile above
//!   the package, record the repository revision references `HEAD`, `refs` and
//!   `packed-refs` and declare the fixed environment names.
//! - `MUST` declare the lockfile once: in `Files` when found or in `Absent`
//!   when absent (mechanism: `Lockfile` probe; `Cargo.lock` skipped in the root
//!   loop).
//! - `MUST` keep package files relative to the package and only the lockfile
//!   absolute (mechanism: root entries use `file_name`; lockfile probe joins
//!   from the package).
//! - Absolute paths stored in the inventory (`Package`, `Repository`, `Lock`,
//!   `References`, `Absent`) MUST use `/` separators so the captured identity
//!   and `LAND_BUILD_IDENTITY_JSON` are the same text on every platform
//!   (mechanism: `Slashed`).
//! - `MUST` record an empty `Repository` when the package belongs to no
//!   repository (mechanism: `Default` fallback).
//! - Refuses an unreadable package directory or entry (mechanism: `Result` with
//!   `Error::IdentityErrorEnum::IO`).
//!
//! ## Limits
//!
//! - Does not watch files created at the package root after the inventory is
//!   read; Cargo cannot name the package directory without also watching
//!   `Target/`, which every build writes.
//! - Does not watch absent paths; they are declared in `Absent` but emit no
//!   directive because Cargo treats a declared missing path as stale on every
//!   build.
//! - Does not include git-ignored entries.
//!
//! Because: Cargo invalidates a build script from `rerun-if-changed`
//! directives, and the identity is only correct if that list and the hashed
//! list are the same list.
//!
//! Implementation detail: `Variable` and `Lockfile` are used by `Fn` alone.
//!
//! Schema index: this file holds `Inventory::IdentityInventory` and declares
//! its children.

pub mod Class;

pub mod Directive;

pub mod Environment;

mod Lockfile;

pub mod Read;

mod Slashed;

mod Variable;

#[cfg(test)]
pub mod Tests;

/// Everything one capture reads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IdentityInventory {
	/// The absolute package directory the capture reads from.
	pub Package: String,

	/// The absolute working tree of the repository the package belongs to, or
	/// the empty string when it belongs to none. `/` separators.
	pub Repository: String,

	/// Package-relative files the capture hashes, and the absolute lockfile
	/// when one was found.
	pub Files: Vec<String>,

	/// Package-relative directories the capture hashes through.
	pub Directories: Vec<String>,

	/// Environment names the capture asks for, with who sets each one.
	pub Environment: Vec<Environment::InventoryEnvironment>,

	/// Absolute repository paths whose movement changes the revision, with `/`
	/// separators.
	pub References: Vec<String>,

	/// The absolute path of the workspace lockfile, when one exists, with `/`
	/// separators.
	pub Lock: Option<String>,

	/// Absolute paths whose absence is part of the identity: creating one of
	/// them changes the build. `/` separators.
	pub Absent: Vec<String>,
}

// Carrier subject Kind for one inventory row.
Carrier::Define_Container_Kind!(
	InventoryKind,
	"IdentityInventory",
	IdentityInventory
);

/// Canonical Container row carrying one inventory row as its Body.
pub type InventoryContainer = Carrier::Container<InventoryKind>;

/// Canonical Item-role alias for one inventory row Container row.
pub type InventoryNotice = Carrier::Notice<InventoryKind>;

impl IdentityInventory {
	/// Wraps one inventory row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> InventoryContainer {
		InventoryContainer::From_Body(NoticeID.into(), self.clone())
	}
}
