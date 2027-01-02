//! # Hosted::File::Writes::Write: write text, skipping identical bytes
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>) -> Result<(), String>`: creates parent directories and
//!   skips the write when the bytes already match.
//! - `MUST` skip the write when existing bytes equal `Text` (mechanism:
//!   `WriteChanged::Fn`).
//!
//! ## Limits
//!
//! - Does not report whether the file changed; use `WriteChanged::Fn` for that.
//! - Creates missing parents through `WriteChangedBytes::Fn`.

/// Creates parent directories and writes `Text` to `Path` when the bytes
/// differ.
pub fn Fn(Path: &Path, Text: &str) -> Result<(), String> {
	super::WriteChanged::Fn(Path, Text).map(|_| ())
}

use std::path::Path;
