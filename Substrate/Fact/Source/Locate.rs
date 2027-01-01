//! # Fact::Locate: resolve a store path from a macro argument
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<PathBuf, String>`: resolve `<Path>` relative to the
//!   calling crate's manifest directory (`CARGO_MANIFEST_DIR`).
//! - Refuses an unset `CARGO_MANIFEST_DIR` with a message naming it.
//!
//! ## Limits
//!
//! - Does not check that the resolved path exists; the caller opens the store.

/// Resolve a store path relative to the calling crate's manifest directory.
pub(super) fn Fn(Path: &str) -> Result<std::path::PathBuf, String> {

	let Root = F!(
		std::env::var("CARGO_MANIFEST_DIR")
			|> Context("CARGO_MANIFEST_DIR is not set")
	)?;

	Ok(std::path::Path::new(&Root).join(Path))
}
