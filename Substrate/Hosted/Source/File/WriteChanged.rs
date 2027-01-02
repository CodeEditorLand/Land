//! # Hosted::File::Writes::WriteChanged: write text and report change
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>) -> Result<bool, String>`: creates parent directories
//!   and writes `Text` to `Path` through `Hosted::File::Writes::WriteAtomicBytes::Fn`
//!   (unique sibling temporary + rename) when the bytes differ; answers whether
//!   the file changed.
//! - `MUST` answer `true` when the bytes changed, `false` when they matched
//!   (mechanism: `WriteChangedBytes::Fn`); an identical target is left
//!   untouched (its mtime is preserved).
//! - `MUST` refuse every failure as `Err` naming the path or operation
//!   (mechanism: `WriteChangedBytes::Fn`).
//! - `MUST` keep the bytes on disk identical to `WriteAtomic::Fn`: callers that
//!   relied on unconditional replacement still observe the same file contents,
//!   only an unchanged file is not rewritten.
//!
//! ## Limits
//!
//! - Compares bytes, not mtimes; an unreadable existing target is treated as
//!   absent and replaced atomically.
//! - Does not fsync the temporary file or its parent directory.
//! - A failed replace after removing the target can leave `<Path>` absent;
//!   callers that need rollback keep their own backup.

/// Creates parent directories and writes `Text` to `Path` when the bytes
/// differ; answers whether the file changed.
pub fn Fn(Path: &Path, Text: &str) -> Result<bool, String> {
	super::WriteChangedBytes::Fn(Path, Text.as_bytes())
}

use std::path::Path;
