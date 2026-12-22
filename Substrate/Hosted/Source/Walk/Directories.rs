//! # Hosted::Walk::Directories: count of direct child directories
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> usize`: counts direct child directories.
//! - `MUST` count the entries `Entries::Fn` returns, not a separate walk
//!   (mechanism: `Entries::Fn`).
//!
//! ## Limits
//!
//! - Does not recurse; a missing or unreadable directory yields `0`.
//! - Counts directories only, not files.

use std::path::Path;

/// Counts the direct child directories of `Dir`.
pub fn Fn(Dir:&Path) -> usize {

	super::Entries::Fn(Dir).iter().filter(|Item| Item.is_dir()).count()
}
