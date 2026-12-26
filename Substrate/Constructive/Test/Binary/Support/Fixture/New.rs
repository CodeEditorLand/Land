//! # Constructive::Test::Binary::Support::Fixture::New

impl super::Struct {

	pub fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("build-binary-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("root");

		Self { Root }
	}
}

use std::path::PathBuf;
