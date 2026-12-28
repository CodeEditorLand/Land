//! # Hosted::File::WriteAtomic: write text through a sibling temporary
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>) -> Result<(), String>`: delegates to
//!   `WriteAtomicBytes::Fn(Path, Text.as_bytes())`, which creates `<Path>`'s
//!   parent directory when missing, writes the bytes to a unique sibling
//!   temporary file and renames it over `<Path>`; when the first rename fails
//!   the existing target is removed once (ignoring only `NotFound`) and the
//!   rename retried.
//! - Refuses every failure as `Err` naming the path and operation (mechanism:
//!   `Result`/`map_err`).
//! - `MUST` remove its temporary file on every failure (best effort).
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or its parent directory.
//! - Does not skip identical bytes; use `WriteChanged::Fn` or
//!   `WriteChangedAtomic::Fn` for change-gated writes.
//! - A failed replace after removing the target can leave `<Path>` absent;
//!   callers that need rollback keep their own backup.

use std::path::Path;

/// Writes `Text` to `At` through a unique sibling temporary file and a rename.
pub fn Fn(At:&Path, Text:&str) -> Result<(), String> {

	super::WriteAtomicBytes::Fn(At, Text.as_bytes())
}
