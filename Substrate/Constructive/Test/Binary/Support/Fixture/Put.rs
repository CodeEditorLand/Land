//! # Constructive::Test::Binary::Support::Fixture::Put: put

impl super::SupportFixtureRow {
	pub fn Put(&self, Kind: &str, Name: &str) -> String {
		let Dir = self.Root.join("Target").join(Kind);

		std::fs::create_dir_all(&Dir).expect("dir");

		let Path = Dir.join(Name);

		std::fs::write(&Path, "bin").expect("file");

		Path.to_string_lossy().to_string()
	}
}

use std::path::PathBuf;
