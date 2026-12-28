//! # Hosted::Test::Behavior::File: file canonicalisation regression
//!
//! ## Contract
//!
//! - `Canonical_Drops_Windows_Verbatim_Prefix`: `File::Canonical::Fn` MUST drop
//!   a Windows `\\?\` verbatim disk prefix and MUST still fall back to the
//!   original path when canonicalisation fails.
//! - `Canonical_Keeps_Reserved_Verbatim_Path`: `File::Canonical::Fn` MUST keep
//!   the verbatim prefix on a reserved multi-dot device name.
//! - `WriteAtomic_Replaces_And_Reports_Errors`: `File::WriteAtomic::Fn` MUST
//!   create missing parents, replace an existing target, leave no temporary
//!   sibling behind and report a blocked parent as an error naming the path.
//! - `WriteChangedAtomic_Preserves_Identical_And_Replaces_Changed`:
//!   `File::WriteChangedAtomic::Fn` MUST create missing parents, replace a
//!   differing target atomically, report `false` and leave an identical target
//!   untouched (mtime preserved), and leave no temporary sibling behind.
//! - `Clear_Removes_And_Recreates`: `File::Clear::Fn` MUST remove a stale tree,
//!   recreate the directory empty and treat a missing directory as clear.
//! - `Workspace_Root_Finds_Workspace_Ancestor`: `File::Workspace_Root::Fn` MUST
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

#[path = "File/WriteChangedAtomic_Preserves_Identical_And_Replaces_Changed.rs"]
pub mod WriteChangedAtomic_Preserves_Identical_And_Replaces_Changed;

#[path = "File/Clear_Removes_And_Recreates.rs"]
pub mod Clear_Removes_And_Recreates;

#[path = "File/Workspace_Root_Finds_Workspace_Ancestor.rs"]
pub mod Workspace_Root_Finds_Workspace_Ancestor;
