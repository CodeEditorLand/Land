//! # Hosted::Test::Behavior::File: file canonicalisation regression
//!
//! ## Contract
//!
//! - `Canonical_Drops_Windows_Verbatim_Prefix`: `File::Reads::Canonical::Fn` MUST drop
//!   a Windows `\\?\` verbatim disk prefix and MUST still fall back to the
//!   original path when canonicalisation fails.
//! - `Canonical_Keeps_Reserved_Verbatim_Path`: `File::Reads::Canonical::Fn` MUST keep
//!   the verbatim prefix on a reserved multi-dot device name.
//! - `WriteAtomic_Replaces_And_Reports_Errors`: `File::Writes::WriteAtomic::Fn` MUST
//!   create missing parents, replace an existing target, leave no temporary
//!   sibling behind and report a blocked parent as an error naming the path.
//! - `WriteChanged_Preserves_Identical_And_Replaces_Changed`:
//!   `File::Writes::WriteChanged::Fn` MUST create missing parents, replace a differing
//!   target atomically, report `false` and leave an identical target untouched
//!   (mtime preserved), and leave no temporary sibling behind.
//! - `Same_Compares_In_Bounded_Chunks_And_WriteChanged_Large_Bytes`:
//!   `File::Writes::Same::Fn` MUST compare a large multi-chunk target in bounded chunks
//!   and `File::Writes::WriteChangedBytes::Fn` MUST skip identical large bytes and
//!   replace differing large bytes exactly.
//! - `CopyChanged_Streams_Compare_Copy_And_Text_Validation`:
//!   `File::Writes::CopyChanged` MUST stream copy-if-changed bytes and UTF-8 text in
//!   bounded chunks, keep identical targets untouched, preserve a character
//!   split at a chunk boundary, and refuse invalid UTF-8 without touching the
//!   target; a new target inherits source permissions while an existing target
//!   keeps its own.
//! - `Clear_Removes_And_Recreates`: `File::Writes::Clear::Fn` MUST remove a stale tree,
//!   recreate the directory empty and treat a missing directory as clear.
//! - `Workspace_Root_Finds_Workspace_Ancestor`: `File::Reads::Workspace_Root::Fn` MUST
//!   return the nearest ancestor whose `Cargo.toml` declares `[workspace]`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "File/Canonical_Drops_Windows_Verbatim_Prefix.rs"]
pub mod Canonical_Drops_Windows_Verbatim_Prefix;

#[path = "File/Canonical_Keeps_Reserved_Verbatim_Path.rs"]
pub mod Canonical_Keeps_Reserved_Verbatim_Path;

#[path = "File/WriteAtomic_Replaces_And_Reports_Errors.rs"]
pub mod WriteAtomic_Replaces_And_Reports_Errors;

#[path = "File/WriteChanged_Preserves_Identical_And_Replaces_Changed.rs"]
pub mod WriteChanged_Preserves_Identical_And_Replaces_Changed;

#[path = "File/Clear_Removes_And_Recreates.rs"]
pub mod Clear_Removes_And_Recreates;

#[path = "File/Workspace_Root_Finds_Workspace_Ancestor.rs"]
pub mod Workspace_Root_Finds_Workspace_Ancestor;

#[path = "File/Same_Compares_In_Bounded_Chunks_And_WriteChanged_Large_Bytes.rs"]
pub mod Same_Compares_In_Bounded_Chunks_And_WriteChanged_Large_Bytes;

#[path = "File/CopyChanged_Streams_Compare_Copy_And_Text_Validation.rs"]
pub mod CopyChanged_Streams_Compare_Copy_And_Text_Validation;
