//! # Identity::Snapshot: which source, exactly
//!
//! ## Contract
//!
//! - `Struct` records the `HEAD` reference, the commit it resolves to (empty
//!   when unborn), and every changed `Entry` sorted by `Path`.
//! - `Read::Fn(&super::Inventory::Struct) ->
//!   super::Error::Result::Type<Struct>`: opens the inventory's repository and
//!   reads status entries that strip to the package, hashing each working-tree
//!   file.
//! - `MUST` record only package-relative paths and working-tree byte digests;
//!   `MUST NOT` record a modification time or which side of the index a change
//!   was on.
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
//! - Does not update the index or read commit contents; status is read with
//!   `update_index(false)`.
//! - A repository with no commit yields `Reference = "HEAD"` and `Commit = ""`.
//!
//! Because: a commit alone does not identify a dirty working tree.
//!
//! Implementation detail: `Status` and `File` are used by `Fn` alone.
//!
//! Cohesive mechanism: `Struct` and `Fn` are the snapshot value and its reader.
//!
//! Schema index: this file holds `Snapshot::Struct` and declares its children.

pub mod Digest;

pub mod Entry;

mod File;

pub mod ImplCanonicalValue;

pub mod ImplSealed;

pub mod Read;

mod Status;

/// The source of one build, as a value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	/// The reference `HEAD` names, or `HEAD` itself when it is detached.
	pub Reference:String,

	/// The commit the reference resolves to, or the empty string when unborn.
	pub Commit:String,

	/// Every status entry that strips to the package, sorted by path.
	pub Changed:Vec<Entry::Struct>,
}
