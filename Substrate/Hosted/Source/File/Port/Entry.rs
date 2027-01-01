//! # Hosted::File::Port::Entry: one directory listing row
//!
//! ## Contract
//!
//! - `PortEntryRow` carries `Name` and `Kind`.
//! - `Name` is the entry's file name, not its full path.
//!
//! ## Limits
//!
//! - No metadata beyond the kind; callers issue `Stat` for size and times.

/// One direct directory entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortEntryRow {
	/// The entry's file name.
	pub Name: String,

	/// The entry's kind without following symbolic links.
	pub Kind: Entry_Kind,
}

use super::Entry_Kind::PortEntry_Kind as Entry_Kind;
