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

impl super::Struct {

	pub(crate) fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("ProjectiveFile-{}-{Name}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
	}
}
