//! # Projective::Test::File::Scratch::Path: the scratch root path
//!
//! ## Contract
//!
//! - `Path(&self) -> &Path` MUST return the scratch root path.
//!
//! ## Limits
//!
//! - Borrows the root path.

impl super::Struct {

	pub(crate) fn Path(&self) -> &std::path::Path { &self.Root }
}
