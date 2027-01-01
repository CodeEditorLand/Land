//! # Hosted::File::WriteAtomicBytes: write bytes through a sibling temporary
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<(), String>`: delegates to
//!   `Hosted::File::WriteAtomicStream::Fn`, which creates `<Path>`'s parent
//!   directory when missing, copies `<Bytes>` to a unique sibling temporary
//!   file, keeps an existing target's permissions and renames it over `<Path>`;
//!   when the first rename fails the existing target is removed once (ignoring
//!   only `NotFound`) and the rename retried.
//! - `WriteAtomic::Fn(<Path>, <Text>)` delegates here with `Text.as_bytes()`,
//!   so text and arbitrary bytes share one atomic writer.
//! - Refuses every failure as `Err` naming the path and operation (mechanism:
//!   `Result`/`map_err`).
//! - `MUST` remove its temporary file on every failure (best effort).
//! - `Is_Temp(<Name>) -> bool`: re-exports `WriteAtomicStream::Is_Temp`, so
//!   cache owners sweep exactly the temporary files the atomic writer can leave
//!   behind.
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or its parent directory.
//! - Does not skip identical bytes; use `WriteChangedBytes::Fn` or
//!   `WriteChanged::Fn` for change-gated writes.
//! - A failed replace after removing the target can leave `<Path>` absent;
//!   callers that need rollback keep their own backup.

/// Writes `Bytes` to `At` through a unique sibling temporary file and a rename.
pub fn Fn(At: &Path, Bytes: &[u8]) -> Result<(), String> {
	super::WriteAtomicStream::Fn(At, Bytes).map(|_| ())
}

use std::path::Path;

pub use super::WriteAtomicStream::Is_Temp;
