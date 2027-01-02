//! # Hosted::Scan::Options: filters and error policy of one recursive file scan
//!
//! ## Contract
//!
//! - `ScanOptionsRow`: the typed scan filter: exact extensions without the
//!   leading dot (`Extensions`), file-name suffixes (`Suffixes`), skipped
//!   directory names (`Skip_Directories`) and transient prefixes
//!   (`Skip_Directory_Prefix`), an optional file-name predicate (`Skip_File`),
//!   workspace-excluded paths with their root (`Excluded`, `Root`), an optional
//!   maximum file size (`Max_Bytes`), whether symbolic links are followed
//!   (`Follow_Links`) and whether unreadable entries are errors
//!   (`Refuse_Errors`).
//! - `Default()` keeps every file, follows no links and ignores unreadable
//!   entries (the historical walker defaults).
//! - Callers that need standard skips use `Policies::Policy::*::Skip_Directories()`
//!   instead of re-listing directory names; standard extension and suffix
//!   filters use `Policies::Extension_Policy::*::Extensions()` (for
//!   `Extensions`) or `Suffixes()` (for `Suffixes`); the policy slices are plain
//!   data.
//! - `MUST` be plain data: filters never read the filesystem themselves.
//!
//! ## Limits
//!
//! - Exact extension matching compares the final extension; suffix matching
//!   compares the whole file name, so both filters can be combined.
//! - Workspace exclusions are checked only when both `Excluded` and `Root` are
//!   present.

use std::path::Path;

/// Filters and error policy of one recursive file scan.
pub struct ScanOptionsRow<'a> {
	/// Exact file extensions without the leading dot; empty keeps every file.
	pub Extensions: &'a [&'a str],

	/// File-name suffixes (for example `.ts`); empty keeps every name.
	pub Suffixes: &'a [&'a str],

	/// Directory names never descended into, matched at any depth.
	pub Skip_Directories: &'a [&'a str],

	/// Directory-name prefixes never descended into (transient staging).
	pub Skip_Directory_Prefix: &'a [&'a str],

	/// Optional predicate on the file name; true skips the file.
	pub Skip_File: Option<&'a dyn Fn(&str) -> bool>,

	/// Workspace-excluded Land-relative POSIX paths; requires `Root`.
	pub Excluded: &'a [String],

	/// Root used to evaluate `Excluded` against scanned paths.
	pub Root: Option<&'a Path>,

	/// Maximum file size in bytes; larger files are skipped.
	pub Max_Bytes: Option<u64>,

	/// Follow symbolic links instead of skipping them.
	pub Follow_Links: bool,

	/// Return an error on unreadable directories, entries or metadata instead
	/// of skipping them.
	pub Refuse_Errors: bool,
}

impl<'a> ScanOptionsRow<'a> {
	/// The default filter: every file, no skipped names, no link following and
	/// ignored unreadable entries.
	pub fn Empty() -> Self {
		ScanOptionsRow {
			Extensions: &[],

			Suffixes: &[],

			Skip_Directories: &[],

			Skip_Directory_Prefix: &[],

			Skip_File: None,

			Excluded: &[],

			Root: None,

			Max_Bytes: None,

			Follow_Links: false,

			Refuse_Errors: false,
		}
	}
}

impl<'a> Default for ScanOptionsRow<'a> {
	fn default() -> Self { Self::Empty() }
}
