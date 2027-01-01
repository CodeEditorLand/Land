//! # Projective::Test::File::Scratch::New: create a scratch directory
//!
//! ## Contract
//!
//! - `New(<Name>) -> Self` MUST create a fresh temp root for the test process
//!   and name.
//!
//! ## Limits
//!
//! - Removes any leftover root with the same name first.

impl super::FileScratch {
	pub(crate) fn New(Name: &str) -> Self {
		Self { Root: TestSupport::Scratch::Dir::Fn("ProjectiveFile", Name) }
	}
}
