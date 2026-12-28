//! # Hosted::File::WriteChangedAtomic: atomic text write that skips identical bytes
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>) -> Result<bool, String>`: delegates to
//!   `WriteChangedBytes::Fn(Path, Text.as_bytes())`: reads the existing bytes
//!   at `Path`; when they already equal `Text`'s bytes the target is left
//!   untouched (its mtime is preserved) and the answer is `false`. Otherwise
//!   `Text` is written through `Hosted::File::WriteAtomicBytes::Fn` (unique
//!   sibling temporary + rename) and the answer is `true`.
//! - `MUST` create missing parents and refuse every failure as `Err` naming the
//!   path or operation (mechanism: `WriteChangedBytes::Fn`).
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

use std::path::Path;

/// Writes `Text` atomically only when the existing bytes differ; answers
/// whether the file changed.
pub fn Fn(At:&Path, Text:&str) -> Result<bool, String> {

	super::WriteChangedBytes::Fn(At, Text.as_bytes())
}
