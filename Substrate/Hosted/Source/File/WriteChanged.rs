//! # Hosted::File::WriteChanged: write text and report change
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>) -> Result<bool, String>`: creates parent directories
//!   and writes `Text` to `Path` when the bytes differ; answers whether the
//!   file changed.
//! - `MUST` answer `true` when the bytes changed, `false` when they matched
//!   (mechanism: `WriteChangedBytes::Fn`).
//!
//! ## Limits
//!
//! - Reports change by byte comparison; it does not compare mtimes.

use std::path::Path;

/// Creates parent directories and writes `Text` to `Path` when the bytes
/// differ; answers whether the file changed.
pub fn Fn(Path:&Path, Text:&str) -> Result<bool, String> {

	super::WriteChangedBytes::Fn(Path, Text.as_bytes())
}
