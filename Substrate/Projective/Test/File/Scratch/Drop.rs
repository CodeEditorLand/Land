//! # Projective::Test::File::Scratch::Drop: remove the scratch directory
//!
//! ## Contract
//!
//! - `impl Drop for Scratch::FileScratch` MUST remove the scratch root.
//!
//! ## Limits
//!
//! - Removal errors are discarded.

impl Drop for super::FileScratch {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}
