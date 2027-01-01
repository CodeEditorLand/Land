//! # Composite::Vocabulary::Version::Version::New: Version::New

impl Version {
	/// Build one version from its numeric components.
	pub fn New(Major: u32, Minor: u32, Patch: Option<u32>) -> Self {
		Self { Major, Minor, Patch }
	}
}

use super::VersionVersion as Version;
